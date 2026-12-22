// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80257220 {
            if v_pc < 0x80256998 {
                if v_pc < 0x802564AC {
                    if v_pc < 0x802561DC {
                        if v_pc >= 0x80256004 && v_pc <= 0x802560AC { f_80256004(n); }
                        else                         if v_pc >= 0x802560B4 && v_pc <= 0x80256140 { f_802560b4(n); }
                        else                         if v_pc >= 0x80256148 && v_pc <= 0x802561B8 { f_80256148(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802561DC && v_pc <= 0x8025626C { f_802561dc(n); }
                        else                         if v_pc >= 0x80256290 && v_pc <= 0x80256320 { f_80256290(n); }
                        else                         if v_pc >= 0x80256344 && v_pc <= 0x802563D4 { f_80256344(n); }
                        else                         if v_pc >= 0x802563F8 && v_pc <= 0x80256488 { f_802563f8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802566C8 {
                        if v_pc >= 0x802564AC && v_pc <= 0x8025653C { f_802564ac(n); }
                        else                         if v_pc >= 0x80256560 && v_pc <= 0x802565F0 { f_80256560(n); }
                        else                         if v_pc >= 0x80256614 && v_pc <= 0x802566A4 { f_80256614(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802566C8 && v_pc <= 0x80256758 { f_802566c8(n); }
                        else                         if v_pc >= 0x8025677C && v_pc <= 0x8025680C { f_8025677c(n); }
                        else                         if v_pc >= 0x80256830 && v_pc <= 0x802568C0 { f_80256830(n); }
                        else                         if v_pc >= 0x802568E4 && v_pc <= 0x80256974 { f_802568e4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80256DE4 {
                    if v_pc < 0x80256B3C {
                        if v_pc >= 0x80256998 && v_pc <= 0x80256A24 { f_80256998(n); }
                        else                         if v_pc >= 0x80256A34 && v_pc <= 0x80256A34 { f_80256a34(n); }
                        else                         if v_pc >= 0x80256AB4 && v_pc <= 0x80256B34 { f_80256ab4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80256B3C && v_pc <= 0x80256BD8 { f_80256b3c(n); }
                        else                         if v_pc >= 0x80256BE4 && v_pc <= 0x80256C68 { f_80256be4(n); }
                        else                         if v_pc >= 0x80256C98 && v_pc <= 0x80256D1C { f_80256c98(n); }
                        else                         if v_pc >= 0x80256D38 && v_pc <= 0x80256DDC { f_80256d38(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80256FA0 {
                        if v_pc >= 0x80256DE4 && v_pc <= 0x80256E70 { f_80256de4(n); }
                        else                         if v_pc >= 0x80256E78 && v_pc <= 0x80256EF8 { f_80256e78(n); }
                        else                         if v_pc >= 0x80256F00 && v_pc <= 0x80256F94 { f_80256f00(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80256FA0 && v_pc <= 0x8025701C { f_80256fa0(n); }
                        else                         if v_pc >= 0x8025703C && v_pc <= 0x8025705C { f_8025703c(n); }
                        else                         if v_pc >= 0x802570DC && v_pc <= 0x80257164 { f_802570dc(n); }
                        else                         if v_pc >= 0x80257178 && v_pc <= 0x80257218 { f_80257178(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80257948 {
                if v_pc < 0x802575C0 {
                    if v_pc < 0x802573DC {
                        if v_pc >= 0x80257220 && v_pc <= 0x8025728C { f_80257220(n); }
                        else                         if v_pc >= 0x802572B0 && v_pc <= 0x8025733C { f_802572b0(n); }
                        else                         if v_pc >= 0x8025735C && v_pc <= 0x802573BC { f_8025735c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802573DC && v_pc <= 0x8025743C { f_802573dc(n); }
                        else                         if v_pc >= 0x8025745C && v_pc <= 0x802574D8 { f_8025745c(n); }
                        else                         if v_pc >= 0x802574F0 && v_pc <= 0x80257528 { f_802574f0(n); }
                        else                         if v_pc >= 0x80257540 && v_pc <= 0x80257540 { f_80257540(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025774C {
                        if v_pc >= 0x802575C0 && v_pc <= 0x8025764C { f_802575c0(n); }
                        else                         if v_pc >= 0x8025766C && v_pc <= 0x802576C4 { f_8025766c(n); }
                        else                         if v_pc >= 0x802576CC && v_pc <= 0x802576CC { f_802576cc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025774C && v_pc <= 0x802577DC { f_8025774c(n); }
                        else                         if v_pc >= 0x802577E8 && v_pc <= 0x802577F4 { f_802577e8(n); }
                        else                         if v_pc >= 0x80257874 && v_pc <= 0x80257874 { f_80257874(n); }
                        else                         if v_pc >= 0x802578C8 && v_pc <= 0x802578C8 { f_802578c8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80257CA8 {
                    if v_pc < 0x80257ACC {
                        if v_pc >= 0x80257948 && v_pc <= 0x802579D8 { f_80257948(n); }
                        else                         if v_pc >= 0x802579E0 && v_pc <= 0x80257A30 { f_802579e0(n); }
                        else                         if v_pc >= 0x80257A34 && v_pc <= 0x80257A4C { f_80257a34(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80257ACC && v_pc <= 0x80257ACC { f_80257acc(n); }
                        else                         if v_pc >= 0x80257B2C && v_pc <= 0x80257B2C { f_80257b2c(n); }
                        else                         if v_pc >= 0x80257BAC && v_pc <= 0x80257C40 { f_80257bac(n); }
                        else                         if v_pc >= 0x80257C48 && v_pc <= 0x80257CA4 { f_80257c48(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80257E24 {
                        if v_pc >= 0x80257CA8 && v_pc <= 0x80257CC0 { f_80257ca8(n); }
                        else                         if v_pc >= 0x80257D40 && v_pc <= 0x80257D40 { f_80257d40(n); }
                        else                         if v_pc >= 0x80257DA4 && v_pc <= 0x80257DA4 { f_80257da4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80257E24 && v_pc <= 0x80257EB8 { f_80257e24(n); }
                        else                         if v_pc >= 0x80257EC0 && v_pc <= 0x80257F1C { f_80257ec0(n); }
                        else                         if v_pc >= 0x80257F20 && v_pc <= 0x80257F38 { f_80257f20(n); }
                        else                         if v_pc >= 0x80257FB8 && v_pc <= 0x80257FB8 { f_80257fb8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80256004 || nxt > 0x80257FB8 { return; }
    }
}

pub fn f_80256004(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256004 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[31] = 0xFFFFFFFF80256010u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6778), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A0700; return;
            }
            0x80256010 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8088)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFC0u64;
                n.r[8] = n.r[25] & n.r[1];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80256030u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43C8), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80278E3C; return;
            }
            0x80256030 => {
                cyc += 31;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D9), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DA), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D8), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D6), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D7), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7430), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1467), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69B4), 0u32);
                n.r[1] = 0xFFFFFFFFC9FD0000u64;
                n.r[1] = n.r[1] | 0x8FE7u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r[10] & n.r[1];
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFBFF0000u64;
                n.r[1] = n.r[1] | 0xC0B0u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802560B4; return;
                } else {
                    cur_pc = 0x802560AC;
                }
            }
            0x802560AC => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802560BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802560B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802560b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802560B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802560BCu64;
                n.cycles = cyc; n.pc = 0x8028B3E0; return;
            }
            0x802560BC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF802560C8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80297530; return;
            }
            0x802560C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802560D0u64;
                n.cycles = cyc; n.pc = 0x80272C50; return;
            }
            0x802560D0 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x400u64;
                let b_taken = n.r[14] != n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802560F8;
                } else {
                    cur_pc = 0x802560E8;
                }
            }
            0x802560E8 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802560F8;
                } else {
                    cur_pc = 0x802560F0;
                }
            }
            0x802560F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802560F8u64;
                n.cycles = cyc; n.pc = 0x801F7850; return;
            }
            0x802560F8 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF8025610Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8026B118; return;
            }
            0x8025610C => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8330)) as i32 as i64 as u64;
                n.r[6] = n.r[24];
                n.r[31] = 0xFFFFFFFF8025612Cu64;
                n.r[5] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8025612C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80256140u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49D0), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8028A42C; return;
            }
            0x80256140 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256148u64;
                n.cycles = cyc; n.pc = 0x802592F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256148(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256148 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x355E), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025615C => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[1] = if n.r[14] < 0x3Cu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x8025617C;
                }
            }
            0x8025617C => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x7468)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80256194 => {
                cyc += 9;
                n.r[15] = 0x4A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5660)) as i32 as i64 as u64;
                n.r[24] = 0x4B0000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFCC10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802561B8;
                }
            }
            0x802561B8 => {
                cyc += 9;
                n.r[9] = 0x4B0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFCC10)) as i32 as i64 as u64;
                n.r[10] = 0x4C0000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8960)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802561DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802561dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802561DC => {
                cyc += 9;
                n.r[13] = 0x4C0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8960)) as i32 as i64 as u64;
                n.r[14] = 0x4C0000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFFD60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[15] as u32, n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256200;
                }
            }
            0x80256200 => {
                cyc += 9;
                n.r[25] = 0x4C0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFFD60)) as i32 as i64 as u64;
                n.r[8] = 0x4C0000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3AC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256224;
                }
            }
            0x80256224 => {
                cyc += 9;
                n.r[11] = 0x4C0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x3AC0)) as i32 as i64 as u64;
                n.r[12] = 0x4D0000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5F90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256248;
                }
            }
            0x80256248 => {
                cyc += 9;
                n.r[24] = 0x4D0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5F90)) as i32 as i64 as u64;
                n.r[15] = 0x4E0000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x2F70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x8025626C;
                }
            }
            0x8025626C => {
                cyc += 9;
                n.r[10] = 0x4E0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x2F70)) as i32 as i64 as u64;
                n.r[9] = 0x4E0000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4E80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80256290; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256290(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256290 => {
                cyc += 9;
                n.r[14] = 0x4E0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4E80)) as i32 as i64 as u64;
                n.r[13] = 0x4E0000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802562B4;
                }
            }
            0x802562B4 => {
                cyc += 9;
                n.r[8] = 0x4E0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[25] = 0x4F0000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8F70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802562D8;
                }
            }
            0x802562D8 => {
                cyc += 9;
                n.r[12] = 0x4F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8F70)) as i32 as i64 as u64;
                n.r[11] = 0x4F0000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5C10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802562FC;
                }
            }
            0x802562FC => {
                cyc += 9;
                n.r[15] = 0x4F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5C10)) as i32 as i64 as u64;
                n.r[24] = 0x500000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x520)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256320;
                }
            }
            0x80256320 => {
                cyc += 9;
                n.r[9] = 0x500000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x520)) as i32 as i64 as u64;
                n.r[10] = 0x500000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7E80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80256344; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256344(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256344 => {
                cyc += 9;
                n.r[13] = 0x500000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7E80)) as i32 as i64 as u64;
                n.r[14] = 0x510000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1340)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[15] as u32, n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256368;
                }
            }
            0x80256368 => {
                cyc += 9;
                n.r[25] = 0x510000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x1340)) as i32 as i64 as u64;
                n.r[8] = 0x520000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3080)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x8025638C;
                }
            }
            0x8025638C => {
                cyc += 9;
                n.r[11] = 0x520000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x3080)) as i32 as i64 as u64;
                n.r[12] = 0x530000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFCD00)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802563B0;
                }
            }
            0x802563B0 => {
                cyc += 9;
                n.r[24] = 0x530000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFCD00)) as i32 as i64 as u64;
                n.r[15] = 0x530000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x2700)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802563D4;
                }
            }
            0x802563D4 => {
                cyc += 9;
                n.r[10] = 0x530000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x2700)) as i32 as i64 as u64;
                n.r[9] = 0x540000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE9B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802563F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802563f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802563F8 => {
                cyc += 9;
                n.r[14] = 0x540000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFE9B0)) as i32 as i64 as u64;
                n.r[13] = 0x550000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFA820)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x8025641C;
                }
            }
            0x8025641C => {
                cyc += 9;
                n.r[8] = 0x550000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFA820)) as i32 as i64 as u64;
                n.r[25] = 0x550000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x2DE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256440;
                }
            }
            0x80256440 => {
                cyc += 9;
                n.r[12] = 0x550000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x2DE0)) as i32 as i64 as u64;
                n.r[11] = 0x550000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5000)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256464;
                }
            }
            0x80256464 => {
                cyc += 9;
                n.r[15] = 0x550000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5000)) as i32 as i64 as u64;
                n.r[24] = 0x560000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xE90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256488;
                }
            }
            0x80256488 => {
                cyc += 9;
                n.r[9] = 0x560000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xE90)) as i32 as i64 as u64;
                n.r[10] = 0x560000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x52D0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802564AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802564ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802564AC => {
                cyc += 9;
                n.r[13] = 0x560000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x52D0)) as i32 as i64 as u64;
                n.r[14] = 0x570000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF3F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[15] as u32, n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802564D0;
                }
            }
            0x802564D0 => {
                cyc += 9;
                n.r[25] = 0x570000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFF3F0)) as i32 as i64 as u64;
                n.r[8] = 0x570000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x21E0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802564F4;
                }
            }
            0x802564F4 => {
                cyc += 9;
                n.r[11] = 0x570000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x21E0)) as i32 as i64 as u64;
                n.r[12] = 0x570000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x36E0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256518;
                }
            }
            0x80256518 => {
                cyc += 9;
                n.r[24] = 0x570000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x36E0)) as i32 as i64 as u64;
                n.r[15] = 0x580000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFA2C0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x8025653C;
                }
            }
            0x8025653C => {
                cyc += 9;
                n.r[10] = 0x580000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFA2C0)) as i32 as i64 as u64;
                n.r[9] = 0x580000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xB60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80256560; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256560(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256560 => {
                cyc += 9;
                n.r[14] = 0x580000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xB60)) as i32 as i64 as u64;
                n.r[13] = 0x590000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8CE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256584;
                }
            }
            0x80256584 => {
                cyc += 9;
                n.r[8] = 0x590000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8CE0)) as i32 as i64 as u64;
                n.r[25] = 0x590000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFBE80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802565A8;
                }
            }
            0x802565A8 => {
                cyc += 9;
                n.r[12] = 0x590000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFBE80)) as i32 as i64 as u64;
                n.r[11] = 0x590000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7B80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802565CC;
                }
            }
            0x802565CC => {
                cyc += 9;
                n.r[15] = 0x590000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7B80)) as i32 as i64 as u64;
                n.r[24] = 0x5A0000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFB7D0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802565F0;
                }
            }
            0x802565F0 => {
                cyc += 9;
                n.r[9] = 0x5A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB7D0)) as i32 as i64 as u64;
                n.r[10] = 0x5A0000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x5840)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80256614; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256614(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256614 => {
                cyc += 9;
                n.r[13] = 0x5A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x5840)) as i32 as i64 as u64;
                n.r[14] = 0x5B0000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xB10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[15] as u32, n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256638;
                }
            }
            0x80256638 => {
                cyc += 9;
                n.r[25] = 0x5B0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xB10)) as i32 as i64 as u64;
                n.r[8] = 0x5B0000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5A30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x8025665C;
                }
            }
            0x8025665C => {
                cyc += 9;
                n.r[11] = 0x5B0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5A30)) as i32 as i64 as u64;
                n.r[12] = 0x5C0000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8BB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256680;
                }
            }
            0x80256680 => {
                cyc += 9;
                n.r[24] = 0x5C0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8BB0)) as i32 as i64 as u64;
                n.r[15] = 0x5C0000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4C80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802566A4;
                }
            }
            0x802566A4 => {
                cyc += 9;
                n.r[10] = 0x5C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4C80)) as i32 as i64 as u64;
                n.r[9] = 0x5D0000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFA9C0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802566C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802566c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802566C8 => {
                cyc += 9;
                n.r[14] = 0x5D0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFA9C0)) as i32 as i64 as u64;
                n.r[13] = 0x5D0000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFCF50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802566EC;
                }
            }
            0x802566EC => {
                cyc += 9;
                n.r[8] = 0x5D0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCF50)) as i32 as i64 as u64;
                n.r[25] = 0x5D0000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x1060)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256710;
                }
            }
            0x80256710 => {
                cyc += 9;
                n.r[12] = 0x5D0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1060)) as i32 as i64 as u64;
                n.r[11] = 0x5E0000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC830)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256734;
                }
            }
            0x80256734 => {
                cyc += 9;
                n.r[15] = 0x5E0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC830)) as i32 as i64 as u64;
                n.r[24] = 0x5E0000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x6EE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256758;
                }
            }
            0x80256758 => {
                cyc += 9;
                n.r[9] = 0x5E0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x6EE0)) as i32 as i64 as u64;
                n.r[10] = 0x5F0000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC800)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025677C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025677c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025677C => {
                cyc += 9;
                n.r[13] = 0x5F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC800)) as i32 as i64 as u64;
                n.r[14] = 0x5F0000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x3A80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[15] as u32, n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802567A0;
                }
            }
            0x802567A0 => {
                cyc += 9;
                n.r[25] = 0x5F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x3A80)) as i32 as i64 as u64;
                n.r[8] = 0x600000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x14B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802567C4;
                }
            }
            0x802567C4 => {
                cyc += 9;
                n.r[11] = 0x600000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x14B0)) as i32 as i64 as u64;
                n.r[12] = 0x610000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFA710)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802567E8;
                }
            }
            0x802567E8 => {
                cyc += 9;
                n.r[24] = 0x610000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFA710)) as i32 as i64 as u64;
                n.r[15] = 0x610000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x3AA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x8025680C;
                }
            }
            0x8025680C => {
                cyc += 9;
                n.r[10] = 0x610000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3AA0)) as i32 as i64 as u64;
                n.r[9] = 0x620000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDD70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80256830; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256830(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256830 => {
                cyc += 9;
                n.r[14] = 0x620000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDD70)) as i32 as i64 as u64;
                n.r[13] = 0x620000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1AF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256854;
                }
            }
            0x80256854 => {
                cyc += 9;
                n.r[8] = 0x620000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1AF0)) as i32 as i64 as u64;
                n.r[25] = 0x620000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x69E0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256878;
                }
            }
            0x80256878 => {
                cyc += 9;
                n.r[12] = 0x620000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x69E0)) as i32 as i64 as u64;
                n.r[11] = 0x630000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xC30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x8025689C;
                }
            }
            0x8025689C => {
                cyc += 9;
                n.r[15] = 0x630000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xC30)) as i32 as i64 as u64;
                n.r[24] = 0x630000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5700)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x802568C0;
                }
            }
            0x802568C0 => {
                cyc += 9;
                n.r[9] = 0x630000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5700)) as i32 as i64 as u64;
                n.r[10] = 0x640000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802568E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802568e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802568E4 => {
                cyc += 9;
                n.r[13] = 0x640000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.r[14] = 0x640000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1F30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[15] as u32, n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256908;
                }
            }
            0x80256908 => {
                cyc += 9;
                n.r[25] = 0x640000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x1F30)) as i32 as i64 as u64;
                n.r[8] = 0x640000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4810)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x8025692C;
                }
            }
            0x8025692C => {
                cyc += 9;
                n.r[11] = 0x640000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4810)) as i32 as i64 as u64;
                n.r[12] = 0x640000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x6080)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256950;
                }
            }
            0x80256950 => {
                cyc += 9;
                n.r[24] = 0x640000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x6080)) as i32 as i64 as u64;
                n.r[15] = 0x640000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7550)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    cur_pc = 0x80256974;
                }
            }
            0x80256974 => {
                cyc += 9;
                n.r[10] = 0x640000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7550)) as i32 as i64 as u64;
                n.r[9] = 0x650000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4FC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80256998; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256998(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256998 => {
                cyc += 9;
                n.r[14] = 0x650000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4FC0)) as i32 as i64 as u64;
                n.r[13] = 0x660000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x950)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80256A00;
                } else {
                    cur_pc = 0x802569BC;
                }
            }
            0x802569BC => {
                cyc += 9;
                n.r[8] = 0x660000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x950)) as i32 as i64 as u64;
                n.r[25] = 0x660000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x5F80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80256A00;
                } else {
                    cur_pc = 0x802569E0;
                }
            }
            0x802569E0 => {
                cyc += 9;
                n.r[12] = 0x660000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5F80)) as i32 as i64 as u64;
                n.r[11] = 0x670000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC900)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                cur_pc = 0x80256A00;
            }
            0x80256A00 => {
                cyc += 9;
                n.r[15] = 0xAu64;
                n.r[24] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80256A24u64;
                n.r[7] = 0xCu64;
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x80256A24 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256a34(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256A34 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A68), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A69), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6A), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6B), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49E8), 0u32);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x49EC), 0u64 as u8);
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x706C)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43CC), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA8), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x741C), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x80256AB4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256ab4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256AB4 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43E0), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43E4), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43E8), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x443C), 0u64 as u16);
                n.r[1] = 0x43070000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xBB8u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0x43070000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x1u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x4418));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x441C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x441D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4420), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4434), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7430), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x49EE), 0u64 as u8);
                cur_pc = 0x80256B34;
            }
            0x80256B34 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0xC50)) as u64;
                n.cycles = cyc; n.pc = 0x80256B3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256b3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256B3C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A84), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[16] as u32);
                let b_taken = n.r[10] == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4456), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256BE4; return;
                } else {
                    cur_pc = 0x80256B64;
                }
            }
            0x80256B64 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3B50)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80256B94;
                } else {
                    cur_pc = 0x80256B74;
                }
            }
            0x80256B74 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8390)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8384)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8358)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80256B94u64;
                n.r[7] = 0x1042u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80256B94 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x60A8)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80256BC4;
                } else {
                    cur_pc = 0x80256BA4;
                }
            }
            0x80256BA4 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF83E4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF83C4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8398)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80256BC4u64;
                n.r[7] = 0x1043u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80256BC4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8EE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80256BD8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5440)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80270ECC; return;
            }
            0x80256BD8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF80256BE4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8D30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D67F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256be4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256BE4 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x359E), 0u64 as u8);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x359F), 0u64 as u8);
                n.r[1] = 0x2u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x80256C50;
                } else {
                    cur_pc = 0x80256C08;
                }
            }
            0x80256C08 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x2000u64;
                if b_taken {
                    cur_pc = 0x80256C50;
                } else {
                    cur_pc = 0x80256C20;
                }
            }
            0x80256C20 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x80256C50;
                } else {
                    cur_pc = 0x80256C28;
                }
            }
            0x80256C28 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x35A0)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80256C40;
                } else {
                    cur_pc = 0x80256C38;
                }
            }
            0x80256C38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256C40u64;
                n.cycles = cyc; n.pc = 0x80294E30; return;
            }
            0x80256C40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256C48u64;
                n.cycles = cyc; n.pc = 0x80294E88; return;
            }
            0x80256C48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256C50u64;
                n.cycles = cyc; n.pc = 0x80294EB8; return;
            }
            0x80256C50 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80256C68u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025615C; return;
            }
            0x80256C68 => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F8C), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[9] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80256C98u64;
                n.r[5] = 0x10u64;
                n.cycles = cyc; n.pc = 0x80257490; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256c98(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256C98 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256CA0u64;
                n.cycles = cyc; n.pc = 0x80285190; return;
            }
            0x80256CA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256CA8u64;
                n.cycles = cyc; n.pc = 0x80275430; return;
            }
            0x80256CA8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80256CB4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802621DC; return;
            }
            0x80256CB4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80256CC0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80262238; return;
            }
            0x80256CC0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80256CCCu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80262150; return;
            }
            0x80256CCC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80256CD8u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7BFF), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802CE840; return;
            }
            0x80256CD8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80256CECu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80256CEC => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80256D04u64;
                n.r[17] = n.r[2];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80256D04 => {
                cyc += 6;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF83EC)) as i32 as i64 as u64;
                n.r[6] = n.r[16];
                n.r[31] = 0xFFFFFFFF80256D1Cu64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80256D1C => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F8C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80256D38u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802A1674; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256d38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256D38 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8418)) as i32 as i64 as u64;
                n.r[6] = n.r[11];
                n.r[31] = 0xFFFFFFFF80256D58u64;
                n.r[5] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80256D58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256D60u64;
                n.cycles = cyc; n.pc = 0x80257234; return;
            }
            0x80256D60 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x80256D80;
                } else {
                    cur_pc = 0x80256D78;
                }
            }
            0x80256D78 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256DE4; return;
                } else {
                    cur_pc = 0x80256D80;
                }
            }
            0x80256D80 => {
                cyc += 12;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80256DD0;
                } else {
                    cur_pc = 0x80256DB0;
                }
            }
            0x80256DB0 => {
                cyc += 6;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[15] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80256DD0;
                } else {
                    cur_pc = 0x80256DC8;
                }
            }
            0x80256DC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80256DD4;
                } else {
                    cur_pc = 0x80256DD0;
                }
            }
            0x80256DD0 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80256DD4;
            }
            0x80256DD4 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256DE4; return;
                } else {
                    cur_pc = 0x80256DDC;
                }
            }
            0x80256DDC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256DE4u64;
                n.cycles = cyc; n.pc = 0x802CF628; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256de4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256DE4 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[16] = n.r[13] ^ 0x20u64;
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x80256E04;
                } else {
                    cur_pc = 0x80256DFC;
                }
            }
            0x80256DFC => {
                cyc += 3;
                n.r[16] = n.r[13] ^ 0x80u64;
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                cur_pc = 0x80256E04;
            }
            0x80256E04 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256E0Cu64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            0x80256E0C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80256E18u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80262320; return;
            }
            0x80256E18 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4410)) as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    cur_pc = 0x80256E58;
                } else {
                    cur_pc = 0x80256E28;
                }
            }
            0x80256E28 => {
                cyc += 10;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[10] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8BF4)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80256E50u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x80256E50 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A86), n.r[2] as u8);
                cur_pc = 0x80256E58;
            }
            0x80256E58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256E60u64;
                n.cycles = cyc; n.pc = 0x802775C0; return;
            }
            0x80256E60 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4A69)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256E78; return;
                } else {
                    cur_pc = 0x80256E70;
                }
            }
            0x80256E70 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256E78u64;
                n.cycles = cyc; n.pc = 0x80286A00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256e78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256E78 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4A6B)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80256E90;
                } else {
                    cur_pc = 0x80256E88;
                }
            }
            0x80256E88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256E90u64;
                n.cycles = cyc; n.pc = 0x802873AC; return;
            }
            0x80256E90 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4A6D)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80256EA8;
                } else {
                    cur_pc = 0x80256EA0;
                }
            }
            0x80256EA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256EA8u64;
                n.cycles = cyc; n.pc = 0x80287AE4; return;
            }
            0x80256EA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256EB0u64;
                n.cycles = cyc; n.pc = 0x802821D0; return;
            }
            0x80256EB0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256EB8u64;
                n.cycles = cyc; n.pc = 0x80282728; return;
            }
            0x80256EB8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80256EC4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281A70; return;
            }
            0x80256EC4 => {
                cyc += 11;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[9] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80256EF8;
                } else {
                    cur_pc = 0x80256EF0;
                }
            }
            0x80256EF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256EF8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80264C20; return;
            }
            0x80256EF8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256F00u64;
                n.cycles = cyc; n.pc = 0x80288220; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256f00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256F00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256F08u64;
                n.cycles = cyc; n.pc = 0x8027BE4C; return;
            }
            0x80256F08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256F10u64;
                n.cycles = cyc; n.pc = 0x80292240; return;
            }
            0x80256F10 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80256F1Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027E344; return;
            }
            0x80256F1C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80256F28u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802807D8; return;
            }
            0x80256F28 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80256F34u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80268664; return;
            }
            0x80256F34 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80256F3Cu64;
                n.cycles = cyc; n.pc = 0x8026A988; return;
            }
            0x80256F3C => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                let b_taken = n.r[15] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025703C; return;
                } else {
                    cur_pc = 0x80256F58;
                }
            }
            0x80256F58 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x43), 0u64 as u8);
                cur_pc = 0x80256F60;
            }
            0x80256F60 => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x1022)) as u64;
                let b_taken = n.r[12] != n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256FA0; return;
                } else {
                    cur_pc = 0x80256F94;
                }
            }
            0x80256F94 => {
                cyc += 3;
                n.r[11] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x43), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256FAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80256FA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80256fa0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80256FA0 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                cur_pc = 0x80256FAC;
            }
            0x80256FAC => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256F60; return;
                } else {
                    cur_pc = 0x80256FB8;
                }
            }
            0x80256FB8 => {
                cyc += 23;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[13] as u32).wrapping_add(0x1000));
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[13] as u32).wrapping_add(0x1004)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[13] as u32).wrapping_add(0x1010)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[13] as u32).wrapping_add(0x100C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.r[25] = n.r32((n.r[12] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[11] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.r[9] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80257014u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80258544; return;
            }
            0x80257014 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025701Cu64;
                n.r[4] = 0x61Fu64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            0x8025701C => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1040)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256F58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025703C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025703c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025703C => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025705Cu64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x802729F0; return;
            }
            0x8025705C => {
                cyc += 33;
                n.r[24] = 0x2000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4452), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x2000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4454), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4456), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x49ED), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F8), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43FC), 0u32);
                n.fpu_mtc1(16, 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4400), 0u32);
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x4444));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x4448));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(6, 0u32);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x49F8));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A3C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A3D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x802570DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802570dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802570DC => {
                cyc += 33;
                n.w32((n.r[1] as u32).wrapping_add(0x4A40), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A44), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6F), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x4AB4));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x4AB8));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x27F8)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x4ABC));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AC0), 0u64 as u8);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x27F4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43E0), n.r[12] as u32);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x27F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43E4), n.r[9] as u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7408)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43E8), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                cur_pc = 0x8025715C;
            }
            0x8025715C => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x24EC), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257178; return;
                } else {
                    cur_pc = 0x80257164;
                }
            }
            0x80257164 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x1590)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49F0), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257198; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80257178; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257178(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257178 => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4B04)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49F0), n.r[11] as u32);
                cur_pc = 0x80257198;
            }
            0x80257198 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x69B4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A5C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A58), 0u32);
                if b_taken {
                    cur_pc = 0x802571BC;
                } else {
                    cur_pc = 0x802571B4;
                }
            }
            0x802571B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802571BCu64;
                n.cycles = cyc; n.pc = 0x8025BD98; return;
            }
            0x802571BC => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = n.r[12] | 0xED00u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[7] = 0xFFFFFFFF80240000u64;
                n.r[9] = ((n.r[12] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[7] = n.r[7] | 0x47C0u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8440)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802571F4u64;
                n.r[6] = n.r[25];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802571F4 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3549)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80257210;
                } else {
                    cur_pc = 0x80257204;
                }
            }
            0x80257204 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF80257210u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802979E0; return;
            }
            0x80257210 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80257218u64;
                n.cycles = cyc; n.pc = 0x802A56C4; return;
            }
            0x80257218 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80257220u64;
                n.cycles = cyc; n.pc = 0x802A5FA8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257220(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257220 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80257234 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                cur_pc = 0x8025723C;
            }
            0x8025723C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x14u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802572F8; return;
                } else {
                    cur_pc = 0x80257250;
                }
            }
            0x80257250 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x7378)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80257268 => {
                cyc += 9;
                n.r[24] = 0x32u64;
                n.r[25] = 0x32u64;
                n.r[8] = 0x32u64;
                n.r[9] = 0xC8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025735C; return;
                } else {
                    cur_pc = 0x8025728C;
                }
            }
            0x8025728C => {
                cyc += 9;
                n.r[10] = 0x32u64;
                n.r[11] = 0x32u64;
                n.r[12] = 0x32u64;
                n.r[13] = 0x32u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025735C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802572B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802572b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802572B0 => {
                cyc += 9;
                n.r[14] = 0xBB8u64;
                n.r[15] = 0x32u64;
                n.r[24] = 0x32u64;
                n.r[25] = 0xC8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025735C; return;
                } else {
                    cur_pc = 0x802572D4;
                }
            }
            0x802572D4 => {
                cyc += 9;
                n.r[8] = 0x32u64;
                n.r[9] = 0x32u64;
                n.r[10] = 0x32u64;
                n.r[11] = 0x7D0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025735C; return;
                } else {
                    cur_pc = 0x802572F8;
                }
            }
            0x802572F8 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x18C7)) as u64;
                let b_taken = n.r[4] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80257318;
                } else {
                    cur_pc = 0x80257308;
                }
            }
            0x80257308 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x8025733C;
                } else {
                    cur_pc = 0x80257310;
                }
            }
            0x80257310 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025735C; return;
                } else {
                    cur_pc = 0x80257318;
                }
            }
            0x80257318 => {
                cyc += 9;
                n.r[12] = 0x1770u64;
                n.r[13] = 0x1388u64;
                n.r[14] = 0x64u64;
                n.r[15] = 0x7D0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[14] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025735C; return;
                } else {
                    cur_pc = 0x8025733C;
                }
            }
            0x8025733C => {
                cyc += 9;
                n.r[24] = 0x3E8u64;
                n.r[25] = 0x3E8u64;
                n.r[8] = 0x64u64;
                n.r[9] = 0x7D0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8025735C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025735c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025735C => {
                cyc += 25;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8030)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8038)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8040)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                cur_pc = 0x802573BC;
            }
            0x802573BC => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8048)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802573DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802573dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802573DC => {
                cyc += 25;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8030)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8038)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x8025743C;
            }
            0x8025743C => {
                cyc += 9;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8040)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025745C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025745c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025745C => {
                cyc += 13;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8048)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80257490 => {
                cyc += 2;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                cur_pc = 0x80257494;
            }
            0x80257494 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.div(n.r[14] as i32, n.r[5] as i32);
                n.r[15] = n.hi;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[15] as u32);
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802574B0;
                } else {
                    cur_pc = 0x802574AC;
                }
            }
            0x802574AC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802574AC); return;
            }
            0x802574B0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[5] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802574C8;
                } else {
                    cur_pc = 0x802574BC;
                }
            }
            0x802574BC => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x802574C8;
                } else {
                    cur_pc = 0x802574C4;
                }
            }
            0x802574C4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802574C4); return;
            }
            0x802574C8 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802574D8;
                } else {
                    cur_pc = 0x802574D0;
                }
            }
            0x802574D0 => {
                cyc += 3;
                n.r[24] = ((n.r[5] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u32);
                cur_pc = 0x802574D8;
            }
            0x802574D8 => {
                cyc += 6;
                n.r[25] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[4] as u32, n.r[9] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802574f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802574F0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.fpu_swc1(12, (n.r[29] as u32).wrapping_add(0x18));
                n.r[31] = 0xFFFFFFFF80257504u64;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            0x80257504 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80257514 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.fpu_swc1(12, (n.r[29] as u32).wrapping_add(0x18));
                n.r[31] = 0xFFFFFFFF80257528u64;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D68F0; return;
            }
            0x80257528 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257540(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257540 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBA000000u64;
                n.r[25] = n.r[25] | 0x1402u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[4] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB6000000u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[14] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[4] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = 0x100000u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x204u64;
                n.r[8] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x1u64;
                n.cycles = cyc; n.pc = 0x802575C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802575c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802575C0 => {
                cyc += 13;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802575F4 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[7] = ((n.r[7] as u32) << 16) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 16) as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8025764C;
                } else {
                    cur_pc = 0x80257628;
                }
            }
            0x80257628 => {
                cyc += 9;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[4] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB7000000u64;
                n.r[13] = 0x1u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025766C; return;
                } else {
                    cur_pc = 0x8025764C;
                }
            }
            0x8025764C => {
                cyc += 9;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[4] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB6000000u64;
                n.r[25] = 0x1u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8025766C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025766c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025766C => {
                cyc += 15;
                n.r[1] = 0x1FFF0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[12] = n.r[6] & n.r[1];
                n.r[13] = 0x4300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[12] as u32);
                n.r[13] = n.r[13] | 0x40u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = n.r[5] & n.r[1];
                n.r[8] = n.r[7] & 0xFFu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802576CC; return;
                } else {
                    cur_pc = 0x802576A8;
                }
            }
            0x802576A8 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802578C8; return;
                } else {
                    cur_pc = 0x802576B4;
                }
            }
            0x802576B4 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257B2C; return;
                } else {
                    cur_pc = 0x802576BC;
                }
            }
            0x802576BC => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257DA4; return;
                } else {
                    cur_pc = 0x802576C4;
                }
            }
            0x802576C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80258018; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802576CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802576cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802576CC => {
                cyc += 33;
                n.r[25] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.r[11] = n.r[25] & 0xFFu64;
                n.r[12] = n.r[11] & 0x7u64;
                n.r[13] = ((n.r[12] as u32) << 21) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[4] as u32);
                n.r[1] = 0xFFFFFFFFFD000000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[14] = n.r[13] | n.r[1];
                n.r[1] = 0x100000u64;
                n.r[15] = n.r[14] | n.r[1];
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.r[13] = n.r[12] & 0xFFu64;
                n.r[14] = n.r[13] & 0x7u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[4] as u32);
                n.r[15] = ((n.r[14] as u32) << 21) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = n.r[15] | n.r[1];
                n.r[1] = 0x100000u64;
                n.r[25] = n.r[24] | n.r[1];
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = 0x7080000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x8025774C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025774c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025774C => {
                cyc += 21;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE6000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[4] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.multu(n.r[12] as u32, n.r[13] as u32);
                n.r[14] = n.lo;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as i32) >> 2) as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802577A8;
                } else {
                    cur_pc = 0x802577A0;
                }
            }
            0x802577A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[25];
                if b_taken {
                    cur_pc = 0x802577AC;
                } else {
                    cur_pc = 0x802577A8;
                }
            }
            0x802577A8 => {
                cyc += 2;
                n.r[8] = 0x7FFu64;
                cur_pc = 0x802577AC;
            }
            0x802577AC => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[24] = n.r[8] & 0xFFFu64;
                n.r[25] = ((n.r[24] as u32) << 12) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[12] = ((n.r[11] as i32) >> 4) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802577C8;
                } else {
                    cur_pc = 0x802577C0;
                }
            }
            0x802577C0 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 4) as i64 as u64;
                cur_pc = 0x802577C8;
            }
            0x802577C8 => {
                cyc += 4;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[12] as i32);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802577DC;
                } else {
                    cur_pc = 0x802577D8;
                }
            }
            0x802577D8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802577D8); return;
            }
            0x802577DC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802577F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802577E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802577e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802577E8 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x802577F4;
                } else {
                    cur_pc = 0x802577F0;
                }
            }
            0x802577F0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802577F0); return;
            }
            0x802577F4 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[14] = n.lo;
                n.r[15] = n.r[14] & 0xFFFu64;
                n.r[11] = n.r[25] | n.r[1];
                n.r[13] = n.r[11] | n.r[15];
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[4] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[11] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[15] = n.r[11] & 0xFFu64;
                n.r[13] = n.r[15] & 0x7u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 21) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 1) as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[4] as u32);
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[14] = n.r[12] | n.r[1];
                n.r[13] = n.r[15] & 0x1FFu64;
                n.r[12] = ((n.r[13] as u32) << 9) as i32 as i64 as u64;
                n.r[24] = n.r[14] | n.r[12];
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[11] = 0x80000u64;
                n.cycles = cyc; n.pc = 0x80257874; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257874(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257874 => {
                cyc += 21;
                n.r[11] = n.r[11] | 0x200u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF2000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r[25] & 0xFFFu64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 12) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = n.r[12] & 0xFFFu64;
                n.r[25] = n.r[15] | n.r[24];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80258018; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802578C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802578c8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802578C8 => {
                cyc += 33;
                n.r[13] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.r[14] = n.r[13] & 0xFFu64;
                n.r[12] = n.r[14] & 0x7u64;
                n.r[15] = ((n.r[12] as u32) << 21) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[4] as u32);
                n.r[1] = 0xFFFFFFFFFD000000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[24] = n.r[15] | n.r[1];
                n.r[1] = 0x100000u64;
                n.r[25] = n.r[24] | n.r[1];
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.r[15] = n.r[12] & 0xFFu64;
                n.r[24] = n.r[15] & 0x7u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[4] as u32);
                n.r[25] = ((n.r[24] as u32) << 21) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[11] = n.r[25] | n.r[1];
                n.r[1] = 0x100000u64;
                n.r[13] = n.r[11] | n.r[1];
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[12] = 0x7080000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x80257948; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257948(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257948 => {
                cyc += 21;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE6000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.multu(n.r[12] as u32, n.r[15] as u32);
                n.r[24] = n.lo;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as i32) >> 1) as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802579A4;
                } else {
                    cur_pc = 0x8025799C;
                }
            }
            0x8025799C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[13];
                if b_taken {
                    cur_pc = 0x802579A8;
                } else {
                    cur_pc = 0x802579A4;
                }
            }
            0x802579A4 => {
                cyc += 2;
                n.r[10] = 0x7FFu64;
                cur_pc = 0x802579A8;
            }
            0x802579A8 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[12] = ((n.r[14] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802579BC;
                } else {
                    cur_pc = 0x802579B4;
                }
            }
            0x802579B4 => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802579BC;
            }
            0x802579BC => {
                cyc += 2;
                let b_taken = (n.r[12] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802579CC;
                } else {
                    cur_pc = 0x802579C4;
                }
            }
            0x802579C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802579E4; return;
                } else {
                    cur_pc = 0x802579CC;
                }
            }
            0x802579CC => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[15] = ((n.r[9] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802579E0; return;
                } else {
                    cur_pc = 0x802579D8;
                }
            }
            0x802579D8 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 3) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802579E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802579e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802579E0 => {
                cyc += 2;
                n.r[9] = n.r[15];
                cur_pc = 0x802579E4;
            }
            0x802579E4 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[25] = ((n.r[24] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802579F8;
                } else {
                    cur_pc = 0x802579F0;
                }
            }
            0x802579F0 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802579F8;
            }
            0x802579F8 => {
                cyc += 2;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80257A08;
                } else {
                    cur_pc = 0x80257A00;
                }
            }
            0x80257A00 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80257A20;
                } else {
                    cur_pc = 0x80257A08;
                }
            }
            0x80257A08 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[11] = ((n.r[8] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80257A1C;
                } else {
                    cur_pc = 0x80257A14;
                }
            }
            0x80257A14 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80257A1C;
            }
            0x80257A1C => {
                cyc += 2;
                n.r[8] = n.r[11];
                cur_pc = 0x80257A20;
            }
            0x80257A20 => {
                cyc += 4;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[8] as i32);
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257A34; return;
                } else {
                    cur_pc = 0x80257A30;
                }
            }
            0x80257A30 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80257A30); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257a34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257A34 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80257A4C;
                } else {
                    cur_pc = 0x80257A40;
                }
            }
            0x80257A40 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x80257A4C;
                } else {
                    cur_pc = 0x80257A48;
                }
            }
            0x80257A48 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80257A48); return;
            }
            0x80257A4C => {
                cyc += 33;
                n.r[15] = n.r[10] & 0xFFFu64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[14] = n.lo;
                n.r[12] = n.r[14] & 0xFFFu64;
                n.r[25] = n.r[24] | n.r[1];
                n.r[11] = n.r[12] | n.r[25];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[12] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[25] = n.r[12] & 0xFFu64;
                n.r[11] = n.r[25] & 0x7u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 21) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[14] = n.r[13] | n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[4] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = n.r[25] & 0x1FFu64;
                n.r[1] = 0x80000u64;
                n.r[15] = n.r[14] | n.r[1];
                n.r[13] = ((n.r[11] as u32) << 9) as i32 as i64 as u64;
                n.r[14] = n.r[15] | n.r[13];
                n.cycles = cyc; n.pc = 0x80257ACC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257acc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257ACC => {
                cyc += 24;
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = 0x80000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF2000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r[24] & 0xFFFu64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32) << 12) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & 0xFFFu64;
                n.r[24] = n.r[25] | n.r[14];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80258018; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80257B2C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257b2c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257B2C => {
                cyc += 33;
                n.r[11] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.r[15] = n.r[11] & 0xFFu64;
                n.r[13] = n.r[15] & 0x7u64;
                n.r[25] = ((n.r[13] as u32) << 21) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[4] as u32);
                n.r[1] = 0xFFFFFFFFFD000000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = n.r[25] | n.r[1];
                n.r[1] = 0x100000u64;
                n.r[24] = n.r[14] | n.r[1];
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.r[25] = n.r[13] & 0xFFu64;
                n.r[14] = n.r[25] & 0x7u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[4] as u32);
                n.r[24] = ((n.r[14] as u32) << 21) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = n.r[24] | n.r[1];
                n.r[1] = 0x100000u64;
                n.r[11] = n.r[12] | n.r[1];
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = 0x7080000u64;
                n.r[13] = n.r[13] | 0x200u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x80257BAC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257bac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257BAC => {
                cyc += 19;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE6000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.multu(n.r[13] as u32, n.r[25] as u32);
                n.r[14] = n.lo;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80257C00;
                } else {
                    cur_pc = 0x80257BF8;
                }
            }
            0x80257BF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[24];
                if b_taken {
                    cur_pc = 0x80257C04;
                } else {
                    cur_pc = 0x80257C00;
                }
            }
            0x80257C00 => {
                cyc += 2;
                n.r[10] = 0x7FFu64;
                cur_pc = 0x80257C04;
            }
            0x80257C04 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[15] = ((n.r[11] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80257C1C;
                } else {
                    cur_pc = 0x80257C14;
                }
            }
            0x80257C14 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80257C1C;
            }
            0x80257C1C => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80257C2C;
                } else {
                    cur_pc = 0x80257C24;
                }
            }
            0x80257C24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257C4C; return;
                } else {
                    cur_pc = 0x80257C2C;
                }
            }
            0x80257C2C => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = n.r[13];
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[25] = ((n.r[9] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257C48; return;
                } else {
                    cur_pc = 0x80257C40;
                }
            }
            0x80257C40 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 3) as i64 as u64;
                n.cycles = cyc; n.pc = 0x80257C48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257c48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257C48 => {
                cyc += 2;
                n.r[9] = n.r[25];
                cur_pc = 0x80257C4C;
            }
            0x80257C4C => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[12] = ((n.r[24] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80257C64;
                } else {
                    cur_pc = 0x80257C5C;
                }
            }
            0x80257C5C => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80257C64;
            }
            0x80257C64 => {
                cyc += 2;
                let b_taken = (n.r[12] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80257C74;
                } else {
                    cur_pc = 0x80257C6C;
                }
            }
            0x80257C6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80257C94;
                } else {
                    cur_pc = 0x80257C74;
                }
            }
            0x80257C74 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = n.r[11];
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[15] = ((n.r[8] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80257C90;
                } else {
                    cur_pc = 0x80257C88;
                }
            }
            0x80257C88 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80257C90;
            }
            0x80257C90 => {
                cyc += 2;
                n.r[8] = n.r[15];
                cur_pc = 0x80257C94;
            }
            0x80257C94 => {
                cyc += 4;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[8] as i32);
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257CA8; return;
                } else {
                    cur_pc = 0x80257CA4;
                }
            }
            0x80257CA4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80257CA4); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257ca8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257CA8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80257CC0;
                } else {
                    cur_pc = 0x80257CB4;
                }
            }
            0x80257CB4 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x80257CC0;
                } else {
                    cur_pc = 0x80257CBC;
                }
            }
            0x80257CBC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80257CBC); return;
            }
            0x80257CC0 => {
                cyc += 33;
                n.r[24] = n.r[10] & 0xFFFu64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[25] = n.lo;
                n.r[14] = n.r[25] & 0xFFFu64;
                n.r[11] = n.r[12] | n.r[1];
                n.r[15] = n.r[14] | n.r[11];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[4] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.r[14] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.w32(n.r[24] as u32, n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = n.r[14] & 0xFFu64;
                n.r[15] = n.r[11] & 0x7u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 21) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[25] = n.r[13] | n.r[1];
                n.r[14] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[4] as u32);
                n.r[15] = ((n.r[11] as i32) >> 3) as i64 as u64;
                n.r[1] = 0x100000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = n.r[25] | n.r[1];
                n.r[13] = n.r[15] & 0x1FFu64;
                n.r[25] = ((n.r[13] as u32) << 9) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80257D40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257d40(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257D40 => {
                cyc += 25;
                n.r[12] = n.r[24] | n.r[25];
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[11] = 0x80000u64;
                n.r[11] = n.r[11] | 0x200u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[4] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF2000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r[14] & 0xFFFu64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 12) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = n.r[25] & 0xFFFu64;
                n.r[14] = n.r[15] | n.r[12];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80258018; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80257DA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257da4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257DA4 => {
                cyc += 33;
                n.r[13] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.r[24] = n.r[13] & 0xFFu64;
                n.r[25] = n.r[24] & 0x7u64;
                n.r[15] = ((n.r[25] as u32) << 21) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[4] as u32);
                n.r[1] = 0xFFFFFFFFFD000000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[12] = n.r[15] | n.r[1];
                n.r[1] = 0x180000u64;
                n.r[14] = n.r[12] | n.r[1];
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.r[15] = n.r[25] & 0xFFu64;
                n.r[12] = n.r[15] & 0x7u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[4] as u32);
                n.r[14] = ((n.r[12] as u32) << 21) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r[14] | n.r[1];
                n.r[1] = 0x180000u64;
                n.r[13] = n.r[11] | n.r[1];
                n.w32(n.r[24] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = 0x7080000u64;
                n.r[25] = n.r[25] | 0x200u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x80257E24; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257e24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257E24 => {
                cyc += 19;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE6000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.multu(n.r[25] as u32, n.r[15] as u32);
                n.r[12] = n.lo;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80257E78;
                } else {
                    cur_pc = 0x80257E70;
                }
            }
            0x80257E70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[14];
                if b_taken {
                    cur_pc = 0x80257E7C;
                } else {
                    cur_pc = 0x80257E78;
                }
            }
            0x80257E78 => {
                cyc += 2;
                n.r[10] = 0x7FFu64;
                cur_pc = 0x80257E7C;
            }
            0x80257E7C => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[24] = ((n.r[13] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80257E94;
                } else {
                    cur_pc = 0x80257E8C;
                }
            }
            0x80257E8C => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80257E94;
            }
            0x80257E94 => {
                cyc += 2;
                let b_taken = (n.r[24] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80257EA4;
                } else {
                    cur_pc = 0x80257E9C;
                }
            }
            0x80257E9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257EC4; return;
                } else {
                    cur_pc = 0x80257EA4;
                }
            }
            0x80257EA4 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r[25];
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[15] = ((n.r[9] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257EC0; return;
                } else {
                    cur_pc = 0x80257EB8;
                }
            }
            0x80257EB8 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 3) as i64 as u64;
                n.cycles = cyc; n.pc = 0x80257EC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257ec0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257EC0 => {
                cyc += 2;
                n.r[9] = n.r[15];
                cur_pc = 0x80257EC4;
            }
            0x80257EC4 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[11] = ((n.r[14] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80257EDC;
                } else {
                    cur_pc = 0x80257ED4;
                }
            }
            0x80257ED4 => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80257EDC;
            }
            0x80257EDC => {
                cyc += 2;
                let b_taken = (n.r[11] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80257EEC;
                } else {
                    cur_pc = 0x80257EE4;
                }
            }
            0x80257EE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80257F0C;
                } else {
                    cur_pc = 0x80257EEC;
                }
            }
            0x80257EEC => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r[13];
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[24] = ((n.r[8] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80257F08;
                } else {
                    cur_pc = 0x80257F00;
                }
            }
            0x80257F00 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80257F08;
            }
            0x80257F08 => {
                cyc += 2;
                n.r[8] = n.r[24];
                cur_pc = 0x80257F0C;
            }
            0x80257F0C => {
                cyc += 4;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[25] as i32, n.r[8] as i32);
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80257F20; return;
                } else {
                    cur_pc = 0x80257F1C;
                }
            }
            0x80257F1C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80257F1C); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257f20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257F20 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80257F38;
                } else {
                    cur_pc = 0x80257F2C;
                }
            }
            0x80257F2C => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x80257F38;
                } else {
                    cur_pc = 0x80257F34;
                }
            }
            0x80257F34 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80257F34); return;
            }
            0x80257F38 => {
                cyc += 33;
                n.r[14] = n.r[10] & 0xFFFu64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[15] = n.lo;
                n.r[12] = n.r[15] & 0xFFFu64;
                n.r[13] = n.r[11] | n.r[1];
                n.r[24] = n.r[12] | n.r[13];
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[12] = ((n.r[7] as i32) >> 8) as i64 as u64;
                n.w32(n.r[14] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0xFFu64;
                n.r[24] = n.r[13] & 0x7u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 21) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[15] = n.r[25] | n.r[1];
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.r[24] = ((n.r[13] as i32) >> 3) as i64 as u64;
                n.r[1] = 0x180000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = n.r[15] | n.r[1];
                n.r[25] = n.r[24] & 0x1FFu64;
                n.r[15] = ((n.r[25] as u32) << 9) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80257FB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80257fb8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80257FB8 => {
                cyc += 25;
                n.r[11] = n.r[14] | n.r[15];
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = 0x80000u64;
                n.r[13] = n.r[13] | 0x200u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF2000000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0xFFFu64;
                n.r[24] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r[15] & 0xFFFu64;
                n.r[12] = n.r[24] | n.r[11];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80258018; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

