// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80298F8C {
            if v_pc < 0x80298784 {
                if v_pc < 0x80298398 {
                    if v_pc < 0x802981D0 {
                        if v_pc >= 0x80298020 && v_pc <= 0x802980B4 { f_80298020(n); }
                        else                         if v_pc >= 0x802980C4 && v_pc <= 0x80298120 { f_802980c4(n); }
                        else                         if v_pc >= 0x80298140 && v_pc <= 0x80298170 { f_80298140(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802981D0 && v_pc <= 0x8029824C { f_802981d0(n); }
                        else                         if v_pc >= 0x80298260 && v_pc <= 0x802982F8 { f_80298260(n); }
                        else                         if v_pc >= 0x802982FC && v_pc <= 0x80298374 { f_802982fc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029853C {
                        if v_pc >= 0x80298398 && v_pc <= 0x80298398 { f_80298398(n); }
                        else                         if v_pc >= 0x80298404 && v_pc <= 0x80298498 { f_80298404(n); }
                        else                         if v_pc >= 0x802984AC && v_pc <= 0x8029851C { f_802984ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029853C && v_pc <= 0x802985A0 { f_8029853c(n); }
                        else                         if v_pc >= 0x802985CC && v_pc <= 0x80298644 { f_802985cc(n); }
                        else                         if v_pc >= 0x80298654 && v_pc <= 0x802986C4 { f_80298654(n); }
                        else                         if v_pc >= 0x802986D0 && v_pc <= 0x8029874C { f_802986d0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80298B14 {
                    if v_pc < 0x8029896C {
                        if v_pc >= 0x80298784 && v_pc <= 0x8029880C { f_80298784(n); }
                        else                         if v_pc >= 0x80298814 && v_pc <= 0x80298880 { f_80298814(n); }
                        else                         if v_pc >= 0x802988B8 && v_pc <= 0x80298934 { f_802988b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029896C && v_pc <= 0x802989F4 { f_8029896c(n); }
                        else                         if v_pc >= 0x80298A08 && v_pc <= 0x80298A84 { f_80298a08(n); }
                        else                         if v_pc >= 0x80298A8C && v_pc <= 0x80298AF8 { f_80298a8c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80298CF4 {
                        if v_pc >= 0x80298B14 && v_pc <= 0x80298B78 { f_80298b14(n); }
                        else                         if v_pc >= 0x80298BB0 && v_pc <= 0x80298C4C { f_80298bb0(n); }
                        else                         if v_pc >= 0x80298C5C && v_pc <= 0x80298CCC { f_80298c5c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80298CF4 && v_pc <= 0x80298D5C { f_80298cf4(n); }
                        else                         if v_pc >= 0x80298D98 && v_pc <= 0x80298E24 { f_80298d98(n); }
                        else                         if v_pc >= 0x80298E44 && v_pc <= 0x80298ED4 { f_80298e44(n); }
                        else                         if v_pc >= 0x80298EF4 && v_pc <= 0x80298F7C { f_80298ef4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802997F8 {
                if v_pc < 0x80299390 {
                    if v_pc < 0x80299194 {
                        if v_pc >= 0x80298F8C && v_pc <= 0x80299020 { f_80298f8c(n); }
                        else                         if v_pc >= 0x80299030 && v_pc <= 0x802990D8 { f_80299030(n); }
                        else                         if v_pc >= 0x802990E0 && v_pc <= 0x8029918C { f_802990e0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80299194 && v_pc <= 0x8029922C { f_80299194(n); }
                        else                         if v_pc >= 0x80299238 && v_pc <= 0x802992CC { f_80299238(n); }
                        else                         if v_pc >= 0x802992E0 && v_pc <= 0x8029937C { f_802992e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80299560 {
                        if v_pc >= 0x80299390 && v_pc <= 0x80299408 { f_80299390(n); }
                        else                         if v_pc >= 0x80299428 && v_pc <= 0x802994D0 { f_80299428(n); }
                        else                         if v_pc >= 0x802994D8 && v_pc <= 0x8029955C { f_802994d8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80299560 && v_pc <= 0x802995D4 { f_80299560(n); }
                        else                         if v_pc >= 0x802995F0 && v_pc <= 0x80299648 { f_802995f0(n); }
                        else                         if v_pc >= 0x802996A4 && v_pc <= 0x80299700 { f_802996a4(n); }
                        else                         if v_pc >= 0x80299758 && v_pc <= 0x802997AC { f_80299758(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80299C0C {
                    if v_pc < 0x802999C8 {
                        if v_pc >= 0x802997F8 && v_pc <= 0x80299874 { f_802997f8(n); }
                        else                         if v_pc >= 0x80299884 && v_pc <= 0x802998FC { f_80299884(n); }
                        else                         if v_pc >= 0x80299924 && v_pc <= 0x802999C0 { f_80299924(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802999C8 && v_pc <= 0x80299A24 { f_802999c8(n); }
                        else                         if v_pc >= 0x80299A34 && v_pc <= 0x80299AAC { f_80299a34(n); }
                        else                         if v_pc >= 0x80299AD4 && v_pc <= 0x80299B70 { f_80299ad4(n); }
                        else                         if v_pc >= 0x80299B78 && v_pc <= 0x80299BF8 { f_80299b78(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80299DF8 {
                        if v_pc >= 0x80299C0C && v_pc <= 0x80299CA4 { f_80299c0c(n); }
                        else                         if v_pc >= 0x80299CB8 && v_pc <= 0x80299D50 { f_80299cb8(n); }
                        else                         if v_pc >= 0x80299D58 && v_pc <= 0x80299DF0 { f_80299d58(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80299DF8 && v_pc <= 0x80299E7C { f_80299df8(n); }
                        else                         if v_pc >= 0x80299EA4 && v_pc <= 0x80299F40 { f_80299ea4(n); }
                        else                         if v_pc >= 0x80299F4C && v_pc <= 0x80299FD8 { f_80299f4c(n); }
                        else                         if v_pc >= 0x80299FE8 && v_pc <= 0x80299FE8 { f_80299fe8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80298020 || nxt > 0x80299FE8 { return; }
    }
}

pub fn f_80298020(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298020 => {
                cyc += 3;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x5C8)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x5CC)) as i32 as i64 as u64;
                cur_pc = 0x80298028;
            }
            0x80298028 => {
                cyc += 13;
                n.r[14] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[9] as u32);
                let b_taken = n.r[16] != 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298028; return; }
                    cur_pc = 0x80298028;
                } else {
                    cur_pc = 0x8029805C;
                }
            }
            0x8029805C => {
                cyc += 5;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5CC)) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[15];
                if b_taken {
                    cur_pc = 0x80298088;
                } else {
                    cur_pc = 0x80298070;
                }
            }
            0x80298070 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5DC)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.w32(n.r[25] as u32, 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5E0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[8] as u32, 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298654; return;
                } else {
                    cur_pc = 0x80298088;
                }
            }
            0x80298088 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5E0)) as i32 as i64 as u64;
                n.r[17] = 0x1u64;
                n.r[1] = if n.r[17] < 0x11u64 { 1 } else { 0 };
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802980C4; return;
                } else {
                    cur_pc = 0x802980A0;
                }
            }
            0x802980A0 => {
                cyc += 5;
                n.r[24] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802980C4; return;
                } else {
                    cur_pc = 0x802980B4;
                }
            }
            0x802980B4 => {
                cyc += 4;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802980A0; return; }
                    cur_pc = 0x802980A0;
                } else {
                    n.cycles = cyc; n.pc = 0x802980C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802980c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802980C4 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[18] = n.r[17];
                n.r[1] = if n.r[12] < n.r[17] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802980DC;
                } else {
                    cur_pc = 0x802980D8;
                }
            }
            0x802980D8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[17] as u32);
                cur_pc = 0x802980DC;
            }
            0x802980DC => {
                cyc += 3;
                n.r[16] = 0x10u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x80298108;
                } else {
                    cur_pc = 0x802980E8;
                }
            }
            0x802980E8 => {
                cyc += 5;
                n.r[13] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x80298108;
                } else {
                    cur_pc = 0x802980FC;
                }
            }
            0x802980FC => {
                cyc += 3;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802980E8; return; }
                    cur_pc = 0x802980E8;
                } else {
                    cur_pc = 0x80298108;
                }
            }
            0x80298108 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x578), n.r[16] as u32);
                n.r[1] = if n.r[16] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80298120;
                } else {
                    cur_pc = 0x8029811C;
                }
            }
            0x8029811C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[16] as u32);
                cur_pc = 0x80298120;
            }
            0x80298120 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5E0)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                n.r[11] = ((n.r[10] as u32) << (n.r[17] as u32 & 31)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[16] { 1 } else { 0 };
                n.w32(n.r[8] as u32, n.r[25] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80298140; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298140(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298140 => {
                cyc += 12;
                n.r[9] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[16] { 1 } else { 0 };
                n.r[13] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298140; return; }
                    cur_pc = 0x80298140;
                } else {
                    cur_pc = 0x80298170;
                }
            }
            0x80298170 => {
                cyc += 24;
                n.r[8] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[17] = 0u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[17] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[19] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802981F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802981D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802981d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802981D0 => {
                cyc += 10;
                n.r[13] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[17] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[16] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802981D0; return; }
                    cur_pc = 0x802981D0;
                } else {
                    cur_pc = 0x802981F8;
                }
            }
            0x802981F8 => {
                cyc += 3;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x5C8)) as i32 as i64 as u64;
                n.r[16] = 0u64;
                cur_pc = 0x80298200;
            }
            0x80298200 => {
                cyc += 5;
                n.r[17] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[22] = if 0u64 < n.r[17] { 1 } else { 0 };
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    cur_pc = 0x8029824C;
                } else {
                    cur_pc = 0x80298214;
                }
            }
            0x80298214 => {
                cyc += 15;
                n.r[10] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x94), n.r[16] as u32);
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[24] as u32);
                cur_pc = 0x8029824C;
            }
            0x8029824C => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5CC)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298200; return; }
                    cur_pc = 0x80298200;
                } else {
                    n.cycles = cyc; n.pc = 0x80298260; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298260(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298260 => {
                cyc += 15;
                n.r[16] = 0u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[16] as u32);
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x574), n.r[25] as u32);
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x514)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x578)) as i32 as i64 as u64;
                n.r[19] = ((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[20] = 0u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                let b_taken = n.r[1] != 0u64;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298630; return;
                } else {
                    cur_pc = 0x8029829C;
                }
            }
            0x8029829C => {
                cyc += 8;
                n.r[14] = ((n.r[18] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C4), n.r[8] as u32);
                n.r[22] = n.r[8];
                n.r[12] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[22] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C4), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029861C; return;
                } else {
                    cur_pc = 0x802982BC;
                }
            }
            0x802982BC => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[10] = ((n.r[21] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029846C; return;
                } else {
                    cur_pc = 0x802982D0;
                }
            }
            0x802982D0 => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x578)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < n.r[13] { 1 } else { 0 };
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x574), n.r[11] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802982FC; return;
                } else {
                    cur_pc = 0x802982F8;
                }
            }
            0x802982F8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802982FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802982fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802982FC => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C4)) as i32 as i64 as u64;
                n.r[17] = ((n.r[18] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[8] = ((n.r[14] as u32) << (n.r[17] as u32 & 31)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x57C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298398; return;
                } else {
                    cur_pc = 0x8029831C;
                }
            }
            0x8029831C => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[18] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[25] { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x57C), n.r[15] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298398; return;
                } else {
                    cur_pc = 0x80298348;
                }
            }
            0x80298348 => {
                cyc += 11;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x57C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = ((n.r[22] as u32) << 1) as i32 as i64 as u64;
                n.r[22] = n.r[14];
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x57C), n.r[22] as u32);
                n.r[12] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < n.r[22] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298398; return;
                } else {
                    cur_pc = 0x80298374;
                }
            }
            0x80298374 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x57C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[13] { 1 } else { 0 };
                n.r[9] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x57C), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298348; return; }
                    cur_pc = 0x80298348;
                } else {
                    n.cycles = cyc; n.pc = 0x80298398; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298398(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298398 => {
                cyc += 27;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x3514)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x3520)) as i32 as i64 as u64;
                n.r[25] = 0x1u64;
                n.r[14] = ((n.r[25] as u32) << (n.r[17] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5DC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[20] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x3514), n.r[10] as u32);
                n.r[11] = ((n.r[20] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[22] = ((n.r[20] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5DC), n.r[22] as u32);
                n.w32(n.r[22] as u32, 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x514), n.r[20] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298458; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80298404; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298404(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298404 => {
                cyc += 22;
                n.r[24] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4C), n.r[16] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[10] = ((n.r[17] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x554), n.r[10] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x558), n.r[20] as u32);
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x555), n.r[15] as u8);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x510)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x554)) as i32 as i64 as u64;
                n.r[11] = ((n.r[21] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[16] as u32) >> (n.r[11] as u32 & 31)) as i32 as i64 as u64;
                n.r[8] = ((n.r[17] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[1] as u32);
                n.r[15] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[15] as u32);
                cur_pc = 0x80298458;
            }
            0x80298458 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[9] = ((n.r[21] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802982D0; return;
                } else {
                    cur_pc = 0x8029846C;
                }
            }
            0x8029846C => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5CC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = ((n.r[18] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[19] < n.r[14] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x555), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x80298498;
                } else {
                    cur_pc = 0x8029848C;
                }
            }
            0x8029848C => {
                cyc += 3;
                n.r[12] = 0x63u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x554), n.r[12] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029851C; return;
                } else {
                    cur_pc = 0x80298498;
                }
            }
            0x80298498 => {
                cyc += 5;
                n.r[24] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5D0)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802984E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802984AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802984ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802984AC => {
                cyc += 4;
                n.r[11] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < 0x100u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802984C8;
                } else {
                    cur_pc = 0x802984BC;
                }
            }
            0x802984BC => {
                cyc += 3;
                n.r[9] = 0x10u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x554), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x802984D0;
                } else {
                    cur_pc = 0x802984C8;
                }
            }
            0x802984C8 => {
                cyc += 3;
                n.r[13] = 0xFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x554), n.r[13] as u8);
                cur_pc = 0x802984D0;
            }
            0x802984D0 => {
                cyc += 4;
                n.r[25] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x558), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x8029851C;
                } else {
                    cur_pc = 0x802984E0;
                }
            }
            0x802984E0 => {
                cyc += 16;
                n.r[8] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5D0)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5D8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5D4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[24] as u32) as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x554), n.r[15] as u8);
                n.r[11] = n.r32((n.r[19] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[8] as u32) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x558), n.r[14] as u16);
                cur_pc = 0x8029851C;
            }
            0x8029851C => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[18] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.r[17] = ((n.r[16] as u32) >> (n.r[21] as u32 & 31)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << (n.r[12] as u32 & 31)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x57C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298570; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029853C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029853c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029853C => {
                cyc += 13;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x554)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[17] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[20] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[1] as u32);
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x57C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[17] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029853C; return; }
                    cur_pc = 0x8029853C;
                } else {
                    cur_pc = 0x80298570;
                }
            }
            0x80298570 => {
                cyc += 6;
                n.r[12] = ((n.r[18] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[15] = 0x1u64;
                n.r[17] = ((n.r[15] as u32) << (n.r[12] as u32 & 31)) as i32 as i64 as u64;
                n.r[11] = n.r[16] & n.r[17];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802985A0;
                } else {
                    cur_pc = 0x80298588;
                }
            }
            0x80298588 => {
                cyc += 6;
                n.r[10] = ((n.r[17] as u32) >> 1) as i32 as i64 as u64;
                n.r[16] = n.r[16] ^ n.r[17];
                n.r[17] = n.r[10];
                n.r[13] = n.r[16] & n.r[17];
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298588; return; }
                    cur_pc = 0x80298588;
                } else {
                    cur_pc = 0x802985A0;
                }
            }
            0x802985A0 => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[24] = ((n.r[14] as u32) << (n.r[21] as u32 & 31)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[16] = n.r[16] ^ n.r[17];
                n.r[15] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = n.r[16] & n.r[15];
                let b_taken = n.r[8] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298608; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802985CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802985cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802985CC => {
                cyc += 15;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x574), n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x574)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << (n.r[21] as u32 & 31)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = n.r[16] & n.r[8];
                let b_taken = n.r[14] != n.r[12];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802985CC; return; }
                    cur_pc = 0x802985CC;
                } else {
                    cur_pc = 0x80298608;
                }
            }
            0x80298608 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C4)) as i32 as i64 as u64;
                n.r[22] = n.r[11];
                n.r[10] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[22] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C4), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802982BC; return;
                } else {
                    cur_pc = 0x8029861C;
                }
            }
            0x8029861C => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x578)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029829C; return;
                } else {
                    cur_pc = 0x80298630;
                }
            }
            0x80298630 => {
                cyc += 5;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = if 0u64 < n.r[2] { 1 } else { 0 };
                n.r[2] = n.r[9];
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298654; return;
                } else {
                    cur_pc = 0x80298644;
                }
            }
            0x80298644 => {
                cyc += 5;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x578)) as i32 as i64 as u64;
                n.r[25] = n.r[2] ^ 0x1u64;
                n.r[25] = if 0u64 < n.r[25] { 1 } else { 0 };
                n.r[2] = n.r[25];
                n.cycles = cyc; n.pc = 0x80298654; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298654(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298654 => {
                cyc += 10;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x5C8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029867C => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69F0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                cur_pc = 0x80298688;
            }
            0x80298688 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFF700)) as i32 as i64 as u64;
                n.r[15] = ((n.r[6] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[12] = n.r16(n.r[25] as u32) as u64;
                n.r[13] = ((n.r[7] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x351C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x3518)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[15] as u32);
                cur_pc = 0x802986C4;
            }
            0x802986C4 => {
                cyc += 3;
                n.r[1] = if n.r[9] < n.r[6] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298708; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802986D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802986d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802986D0 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[13] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[15] as u32);
                n.r[14] = ((n.r[24] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[6] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[14];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802986D0; return; }
                    cur_pc = 0x802986D0;
                } else {
                    cur_pc = 0x80298708;
                }
            }
            0x80298708 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = n.r[10] & n.r[25];
                n.r[24] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[8] = n.r8(n.r[14] as u32) as u64;
                n.r[1] = if n.r[8] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802987BC; return;
                } else {
                    cur_pc = 0x8029872C;
                }
            }
            0x8029872C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[10] = ((n.r[10] as u32) >> (n.r[15] as u32 & 31)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298784; return;
                } else {
                    cur_pc = 0x8029874C;
                }
            }
            0x8029874C => {
                cyc += 14;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[25] as u32);
                n.r[12] = ((n.r[15] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[12];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029874C; return; }
                    cur_pc = 0x8029874C;
                } else {
                    n.cycles = cyc; n.pc = 0x80298784; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298784(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298784 => {
                cyc += 14;
                n.r[13] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x900)) as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & n.r[10];
                n.r[12] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[8] = n.r8(n.r[13] as u32) as u64;
                n.r[1] = if n.r[8] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029872C; return;
                } else {
                    cur_pc = 0x802987BC;
                }
            }
            0x802987BC => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0x10u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x1)) as u64;
                n.r[24] = n.r8((n.r[14] as u32).wrapping_add(0x1)) as u64;
                n.r[10] = ((n.r[10] as u32) >> (n.r[15] as u32 & 31)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[1];
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80298800;
                } else {
                    cur_pc = 0x802987D8;
                }
            }
            0x802987D8 => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69C4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, n.r[12] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802986C4; return;
                } else {
                    cur_pc = 0x80298800;
                }
            }
            0x80298800 => {
                cyc += 3;
                n.r[1] = 0xFu64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298A5C; return;
                } else {
                    cur_pc = 0x8029880C;
                }
            }
            0x8029880C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029884C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80298814; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298814(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298814 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[12] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[14] as u32);
                n.r[24] = ((n.r[15] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[24];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298814; return; }
                    cur_pc = 0x80298814;
                } else {
                    cur_pc = 0x8029884C;
                }
            }
            0x8029884C => {
                cyc += 13;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x900)) as u64;
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r[12] & n.r[10];
                n.r[1] = if n.r[9] < n.r[7] { 1 } else { 0 };
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[10] = ((n.r[10] as u32) >> (n.r[8] as u32 & 31)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802988B8; return;
                } else {
                    cur_pc = 0x80298880;
                }
            }
            0x80298880 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[14] as u32);
                n.r[13] = ((n.r[15] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[7] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[13];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298880; return; }
                    cur_pc = 0x80298880;
                } else {
                    n.cycles = cyc; n.pc = 0x802988B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802988b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802988B8 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = n.r[10] & n.r[25];
                n.r[15] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[8] = n.r8(n.r[13] as u32) as u64;
                n.r[1] = if n.r[8] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029896C; return;
                } else {
                    cur_pc = 0x802988DC;
                }
            }
            0x802988DC => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[10] = ((n.r[10] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80298934;
                } else {
                    cur_pc = 0x802988FC;
                }
            }
            0x802988FC => {
                cyc += 14;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[13] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[25] as u32);
                n.r[12] = ((n.r[14] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[12];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802988FC; return; }
                    cur_pc = 0x802988FC;
                } else {
                    cur_pc = 0x80298934;
                }
            }
            0x80298934 => {
                cyc += 14;
                n.r[24] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x900)) as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & n.r[10];
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[8] = n.r8(n.r[24] as u32) as u64;
                n.r[1] = if n.r[8] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802988DC; return; }
                    cur_pc = 0x802988DC;
                } else {
                    n.cycles = cyc; n.pc = 0x8029896C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029896c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029896C => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[10] = ((n.r[10] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802989C0;
                } else {
                    cur_pc = 0x80298988;
                }
            }
            0x80298988 => {
                cyc += 14;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[15] as u32);
                n.r[13] = ((n.r[14] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[8] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[10] = n.r[10] | n.r[13];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298988; return; }
                    cur_pc = 0x80298988;
                } else {
                    cur_pc = 0x802989C0;
                }
            }
            0x802989C0 => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x900)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as u64;
                n.r[24] = n.r[15] & n.r[10];
                n.r[10] = ((n.r[10] as u32) >> (n.r[8] as u32 & 31)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802989F4;
            }
            0x802989F4 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r[14];
                n.r[25] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[8] = n.r[11];
                n.cycles = cyc; n.pc = 0x80298A08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298a08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298A08 => {
                cyc += 15;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69C4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[24] as u32) as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[12] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                cur_pc = 0x80298A40;
            }
            0x80298A40 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298A08; return; }
                    cur_pc = 0x80298A08;
                } else {
                    cur_pc = 0x80298A48;
                }
            }
            0x80298A48 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802989F4; return;
                } else {
                    cur_pc = 0x80298A54;
                }
            }
            0x80298A54 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802986C4; return;
                } else {
                    cur_pc = 0x80298A5C;
                }
            }
            0x80298A5C => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69F0), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x351C), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3518), n.r[9] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80298A84 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3518)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80298A8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298a8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298A8C => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r[4] & 0x7u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x351C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69F0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[4] < 0x10u64 { 1 } else { 0 };
                n.r[5] = ((n.r[5] as u32) >> (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80298AF8;
                } else {
                    cur_pc = 0x80298AC0;
                }
            }
            0x80298AC0 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[12] as u32);
                n.r[11] = ((n.r[10] as u32) << (n.r[4] as u32 & 31)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[4] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[5] = n.r[5] | n.r[11];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298AC0; return; }
                    cur_pc = 0x80298AC0;
                } else {
                    cur_pc = 0x80298AF8;
                }
            }
            0x80298AF8 => {
                cyc += 7;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[13] = n.r[5] & 0xFFFFu64;
                n.r[14] = ((n.r[5] as u32) >> 16) as i32 as i64 as u64;
                n.r[1] = if n.r[4] < 0x10u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[5] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298B4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80298B14; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298b14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298B14 => {
                cyc += 14;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[25] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[11] as u32);
                n.r[10] = ((n.r[9] as u32) << (n.r[4] as u32 & 31)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[4] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[5] = n.r[5] | n.r[10];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298B14; return; }
                    cur_pc = 0x80298B14;
                } else {
                    cur_pc = 0x80298B4C;
                }
            }
            0x80298B4C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[5] as u32) >> 16) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[6] = n.r[12];
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298BF0; return;
                } else {
                    cur_pc = 0x80298B6C;
                }
            }
            0x80298B6C => {
                cyc += 3;
                n.r[1] = if n.r[4] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298BB0; return;
                } else {
                    cur_pc = 0x80298B78;
                }
            }
            0x80298B78 => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[25] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[24] as u32);
                n.r[10] = ((n.r[9] as u32) << (n.r[4] as u32 & 31)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[4] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[5] = n.r[5] | n.r[10];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298B78; return; }
                    cur_pc = 0x80298B78;
                } else {
                    n.cycles = cyc; n.pc = 0x80298BB0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298bb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298BB0 => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x69C4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) >> 8) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8(n.r[12] as u32, n.r[5] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[6] = n.r[9];
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                let b_taken = n.r[6] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298B6C; return;
                } else {
                    cur_pc = 0x80298BF0;
                }
            }
            0x80298BF0 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69F0), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x351C), n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3518), n.r[4] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80298C18 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFB40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), 0u32);
                cur_pc = 0x80298C24;
            }
            0x80298C24 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[14] = 0x8u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (144i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298C24; return; }
                    cur_pc = 0x80298C24;
                } else {
                    cur_pc = 0x80298C4C;
                }
            }
            0x80298C4C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298C84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80298C5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298c5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298C5C => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[11] = 0x9u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298C5C; return; }
                    cur_pc = 0x80298C5C;
                } else {
                    cur_pc = 0x80298C84;
                }
            }
            0x80298C84 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (280i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80298CBC;
                } else {
                    cur_pc = 0x80298C94;
                }
            }
            0x80298C94 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[8] = 0x7u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (280i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298C94; return; }
                    cur_pc = 0x80298C94;
                } else {
                    cur_pc = 0x80298CBC;
                }
            }
            0x80298CBC => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (288i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298CF4; return;
                } else {
                    cur_pc = 0x80298CCC;
                }
            }
            0x80298CCC => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[14] = 0x8u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (288i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298CCC; return; }
                    cur_pc = 0x80298CCC;
                } else {
                    n.cycles = cyc; n.pc = 0x80298CF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298cf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298CF4 => {
                cyc += 15;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[12] = 0x7u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF684)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x4B8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x4B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4B0), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFF644)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[5] = 0x120u64;
                n.r[31] = 0xFFFFFFFF80298D30u64;
                n.r[6] = 0x101u64;
                n.cycles = cyc; n.pc = 0x80297FE0; return;
            }
            0x80298D30 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), 0u32);
                cur_pc = 0x80298D34;
            }
            0x80298D34 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[24] = 0x5u64;
                n.r[25] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4BC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (30i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4BC), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298D34; return; }
                    cur_pc = 0x80298D34;
                } else {
                    cur_pc = 0x80298D5C;
                }
            }
            0x80298D5C => {
                cyc += 15;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[12] = 0x5u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x4B4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x4AC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4AC), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFF6A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[5] = 0x1Eu64;
                n.r[31] = 0xFFFFFFFF80298D98u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80297FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298d98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298D98 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x4B8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x4B4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x4B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80298DACu64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x4AC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029867C; return;
            }
            0x80298DAC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x4C0)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80298DC0 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFA98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF803A0000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x3518)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[17] as u32);
                n.r[17] = 0xFFFFFFFF803A0000u64;
                n.r[1] = if n.r[16] < 0x5u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[18] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_sub(0x351C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80298E24;
                } else {
                    cur_pc = 0x80298DEC;
                }
            }
            0x80298DEC => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[9] as u32);
                n.r[8] = ((n.r[25] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x5u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298DEC; return; }
                    cur_pc = 0x80298DEC;
                } else {
                    cur_pc = 0x80298E24;
                }
            }
            0x80298E24 => {
                cyc += 8;
                n.r[10] = n.r[17] & 0x1Fu64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x101)) as i32 as i64 as u64;
                n.r[12] = ((n.r[17] as u32) >> 5) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x5u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x53C), n.r[11] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[17] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298E7C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80298E44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298e44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298E44 => {
                cyc += 14;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[15] as u32);
                n.r[8] = ((n.r[25] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x5u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298E44; return; }
                    cur_pc = 0x80298E44;
                } else {
                    cur_pc = 0x80298E7C;
                }
            }
            0x80298E7C => {
                cyc += 8;
                n.r[9] = n.r[17] & 0x1Fu64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[17] as u32) >> 5) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x4u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x538), n.r[10] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[17] = n.r[11];
                if b_taken {
                    cur_pc = 0x80298ED4;
                } else {
                    cur_pc = 0x80298E9C;
                }
            }
            0x80298E9C => {
                cyc += 14;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[14] as u32);
                n.r[8] = ((n.r[25] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x4u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298E9C; return; }
                    cur_pc = 0x80298E9C;
                } else {
                    cur_pc = 0x80298ED4;
                }
            }
            0x80298ED4 => {
                cyc += 8;
                n.r[15] = n.r[17] & 0xFu64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[17] as u32) >> 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x540), n.r[9] as u32);
                n.r[17] = n.r[10];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298F7C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80298EF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298ef4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298EF4 => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x3u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80298F38;
                } else {
                    cur_pc = 0x80298F00;
                }
            }
            0x80298F00 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[13] as u32);
                n.r[8] = ((n.r[25] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x3u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298F00; return; }
                    cur_pc = 0x80298F00;
                } else {
                    cur_pc = 0x80298F38;
                }
            }
            0x80298F38 => {
                cyc += 17;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r[17] & 0x7u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x9D0)) as u64;
                n.r[24] = ((n.r[17] as u32) >> 3) as i32 as i64 as u64;
                n.r[17] = n.r[24];
                n.r[9] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x540)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298EF4; return; }
                    cur_pc = 0x80298EF4;
                } else {
                    cur_pc = 0x80298F7C;
                }
            }
            0x80298F7C => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0x13u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80298FBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80298F8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80298f8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80298F8C => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x9D0)) as u64;
                n.r[14] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x40), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0x13u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80298F8C; return; }
                    cur_pc = 0x80298F8C;
                } else {
                    cur_pc = 0x80298FBC;
                }
            }
            0x80298FBC => {
                cyc += 12;
                n.r[25] = 0x7u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x550)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x548), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = 0x13u64;
                n.r[6] = 0x13u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF80298FECu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x80297FE0; return;
            }
            0x80298FEC => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x53C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x538)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x900)) as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x554), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x55C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x564), 0u32);
                let b_taken = n.r[10] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x558), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802992E0; return;
                } else {
                    cur_pc = 0x80299020;
                }
            }
            0x80299020 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029906C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299030; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299030(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299030 => {
                cyc += 15;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[14] as u32);
                n.r[15] = ((n.r[13] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[15];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80299030; return; }
                    cur_pc = 0x80299030;
                } else {
                    cur_pc = 0x8029906C;
                }
            }
            0x8029906C => {
                cyc += 14;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x558)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x550)) as i32 as i64 as u64;
                n.r[10] = n.r[17] & n.r[11];
                n.r[24] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54C), n.r[12] as u32);
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[13] as u32);
                n.r[15] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as u64;
                n.r[17] = ((n.r[17] as u32) >> (n.r[13] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802990C8;
                } else {
                    cur_pc = 0x802990A4;
                }
            }
            0x802990A4 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x55C), n.r[15] as u32);
                n.r[14] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x40), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802992CC; return;
                } else {
                    cur_pc = 0x802990C8;
                }
            }
            0x802990C8 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[1] = 0x10u64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = if n.r[16] < 0x2u64 { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029917C; return;
                } else {
                    cur_pc = 0x802990D8;
                }
            }
            0x802990D8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299118; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802990E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802990e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802990E0 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[12] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[14] as u32);
                n.r[15] = ((n.r[8] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[15];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802990E0; return; }
                    cur_pc = 0x802990E0;
                } else {
                    cur_pc = 0x80299118;
                }
            }
            0x80299118 => {
                cyc += 10;
                n.r[9] = n.r[17] & 0x3u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[11] as u32);
                n.r[10] = ((n.r[17] as u32) >> 2) as i32 as i64 as u64;
                n.r[18] = n.r[11];
                n.r[24] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[17] = n.r[10];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802992CC; return;
                } else {
                    cur_pc = 0x80299140;
                }
            }
            0x80299140 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x55C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[18] = n.r[9];
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[14] as u32);
                let b_taken = n.r[18] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80299140; return; }
                    cur_pc = 0x80299140;
                } else {
                    cur_pc = 0x80299174;
                }
            }
            0x80299174 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802992CC; return;
                } else {
                    cur_pc = 0x8029917C;
                }
            }
            0x8029917C => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[1] = 0x11u64;
                let b_taken = n.r[11] != n.r[1];
                n.r[1] = if n.r[16] < 0x3u64 { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029922C; return;
                } else {
                    cur_pc = 0x8029918C;
                }
            }
            0x8029918C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802991CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299194; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299194(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299194 => {
                cyc += 14;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[13] as u32);
                n.r[15] = ((n.r[8] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x3u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[15];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80299194; return; }
                    cur_pc = 0x80299194;
                } else {
                    cur_pc = 0x802991CC;
                }
            }
            0x802991CC => {
                cyc += 10;
                n.r[14] = n.r[17] & 0x7u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[9] as u32);
                n.r[10] = ((n.r[17] as u32) >> 3) as i32 as i64 as u64;
                n.r[18] = n.r[9];
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[17] = n.r[10];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x80299224;
                } else {
                    cur_pc = 0x802991F4;
                }
            }
            0x802991F4 => {
                cyc += 12;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x40), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[18] = n.r[13];
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[12] as u32);
                let b_taken = n.r[18] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802991F4; return; }
                    cur_pc = 0x802991F4;
                } else {
                    cur_pc = 0x80299224;
                }
            }
            0x80299224 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x55C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802992CC; return;
                } else {
                    cur_pc = 0x8029922C;
                }
            }
            0x8029922C => {
                cyc += 3;
                n.r[1] = if n.r[16] < 0x7u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299270; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299238; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299238(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299238 => {
                cyc += 14;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[11] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[8] as u32);
                n.r[25] = ((n.r[24] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x7u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[25];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80299238; return; }
                    cur_pc = 0x80299238;
                } else {
                    cur_pc = 0x80299270;
                }
            }
            0x80299270 => {
                cyc += 10;
                n.r[15] = n.r[17] & 0x7Fu64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0xB)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[12] as u32);
                n.r[13] = ((n.r[17] as u32) >> 7) as i32 as i64 as u64;
                n.r[18] = n.r[12];
                n.r[14] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[17] = n.r[13];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFF9)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802992C8;
                } else {
                    cur_pc = 0x80299298;
                }
            }
            0x80299298 => {
                cyc += 12;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x40), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x560)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[18] = n.r[8];
                n.r[15] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x564), n.r[9] as u32);
                let b_taken = n.r[18] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x560), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80299298; return; }
                    cur_pc = 0x80299298;
                } else {
                    cur_pc = 0x802992C8;
                }
            }
            0x802992C8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x55C), 0u32);
                cur_pc = 0x802992CC;
            }
            0x802992CC => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x564)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x554)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299020; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802992E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802992e0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802992E0 => {
                cyc += 20;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x8DC)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x351C), n.r[17] as u32);
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF684)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x550)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3518), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFF644)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x53C)) as i32 as i64 as u64;
                n.r[6] = 0x101u64;
                n.r[31] = 0xFFFFFFFF80299330u64;
                n.w32((n.r[29] as u32).wrapping_add(0x548), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80297FE0; return;
            }
            0x80299330 => {
                cyc += 19;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x53C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x8D8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x54C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x544)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFF6A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x538)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF8029937Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x544), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80297FE0; return;
            }
            0x8029937C => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x550)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x54C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x548)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80299390u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x544)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029867C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299390(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299390 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x568)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802993AC => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFF803A0000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x3518)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.r[17] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                let b_taken = n.r[16] != 0u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_sub(0x351C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80299408;
                } else {
                    cur_pc = 0x802993D4;
                }
            }
            0x802993D4 => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[9] as u32);
                n.r[8] = ((n.r[25] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802993D4; return; }
                    cur_pc = 0x802993D4;
                } else {
                    cur_pc = 0x80299408;
                }
            }
            0x80299408 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = n.r[17] & 0x1u64;
                n.r[12] = ((n.r[17] as u32) >> 1) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x2u64 { 1 } else { 0 };
                n.r[17] = n.r[12];
                let b_taken = n.r[1] == 0u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299460; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299428; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299428(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299428 => {
                cyc += 14;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[15] as u32);
                n.r[8] = ((n.r[25] as u32) << (n.r[16] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if n.r[16] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[17] = n.r[17] | n.r[8];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80299428; return; }
                    cur_pc = 0x80299428;
                } else {
                    cur_pc = 0x80299460;
                }
            }
            0x80299460 => {
                cyc += 13;
                n.r[9] = n.r[17] & 0x3u64;
                n.r[10] = ((n.r[17] as u32) >> 2) as i32 as i64 as u64;
                n.r[17] = n.r[10];
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x351C), n.r[17] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3518), n.r[16] as u32);
                n.r[1] = 0x2u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802994A4;
                } else {
                    cur_pc = 0x80299494;
                }
            }
            0x80299494 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029949Cu64;
                n.cycles = cyc; n.pc = 0x80298DC0; return;
            }
            0x8029949C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802994E4; return;
                } else {
                    cur_pc = 0x802994A4;
                }
            }
            0x802994A4 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802994C0;
                } else {
                    cur_pc = 0x802994B0;
                }
            }
            0x802994B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802994B8u64;
                n.cycles = cyc; n.pc = 0x80298A84; return;
            }
            0x802994B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802994E4; return;
                } else {
                    cur_pc = 0x802994C0;
                }
            }
            0x802994C0 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802994E0; return;
                } else {
                    cur_pc = 0x802994D0;
                }
            }
            0x802994D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802994D8u64;
                n.cycles = cyc; n.pc = 0x80298C18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802994d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802994D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802994E4;
                } else {
                    cur_pc = 0x802994E0;
                }
            }
            0x802994E0 => {
                cyc += 2;
                n.r[2] = 0x2u64;
                cur_pc = 0x802994E4;
            }
            0x802994E4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802994F8 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69F0), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                cur_pc = 0x80299504;
            }
            0x80299504 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3518), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x351C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x8029951C;
            }
            0x8029951C => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3514), 0u32);
                n.r[31] = 0xFFFFFFFF8029952Cu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802993AC; return;
            }
            0x8029952C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80299544;
                } else {
                    cur_pc = 0x8029953C;
                }
            }
            0x8029953C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802995D4; return;
                } else {
                    cur_pc = 0x80299544;
                }
            }
            0x80299544 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x3514)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299560; return;
                } else {
                    cur_pc = 0x8029955C;
                }
            }
            0x8029955C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80299560; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299560(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299560 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029951C; return;
                } else {
                    cur_pc = 0x8029956C;
                }
            }
            0x8029956C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x3518)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802995BC;
                } else {
                    cur_pc = 0x80299580;
                }
            }
            0x80299580 => {
                cyc += 15;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x3518)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3518), n.r[10] as u32);
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x3518)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[12] as u32);
                n.r[1] = if n.r[13] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80299580; return; }
                    cur_pc = 0x80299580;
                } else {
                    cur_pc = 0x802995BC;
                }
            }
            0x802995BC => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[2] = 0u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[24] as u32);
                cur_pc = 0x802995D4;
            }
            0x802995D4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802995f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802995F0 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD580)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B03), n.r[14] as u8);
                n.r[31] = 0xFFFFFFFF8029961Cu64;
                n.r[5] = n.r[14];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8029961C => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x6B03)) as u64;
                n.r[1] = if n.r[15] < 0xAu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299BE4; return;
                } else {
                    cur_pc = 0x80299630;
                }
            }
            0x80299630 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x2A04)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80299648 => {
                cyc += 23;
                n.r[24] = 0x26u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B02), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = 0x28u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B01), n.r[25] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0x28u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B00), n.r[8] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0x0u64;
                n.r[11] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[11] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0x0u64;
                n.r[13] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[13] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B04), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299BF8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802996A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802996a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802996A4 => {
                cyc += 23;
                n.r[14] = 0x26u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B02), n.r[14] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0x2Bu64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B01), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0x2Bu64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B00), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0x0u64;
                n.r[9] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0x0u64;
                n.r[11] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[11] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B04), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299BF8; return;
                } else {
                    cur_pc = 0x80299700;
                }
            }
            0x80299700 => {
                cyc += 22;
                n.r[12] = 0x31u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B02), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0x32u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B01), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0x32u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B00), n.r[14] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0x0u64;
                n.r[25] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[25] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0x0u64;
                n.r[9] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B04), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299BF8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299758; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299758(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299758 => {
                cyc += 21;
                n.r[15] = 0x2Fu64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B02), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B01), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B00), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0x0u64;
                n.r[11] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[11] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0x0u64;
                n.r[13] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[13] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B04), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299BF8; return;
                } else {
                    cur_pc = 0x802997AC;
                }
            }
            0x802997AC => {
                cyc += 19;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0x37u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B02), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = 0x37u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B01), n.r[25] as u8);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0x37u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x37)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B00), n.r[8] as u8);
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299818; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802997F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802997f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802997F8 => {
                cyc += 6;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x37)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[25] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80299818;
                } else {
                    cur_pc = 0x80299810;
                }
            }
            0x80299810 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8029981C;
                } else {
                    cur_pc = 0x80299818;
                }
            }
            0x80299818 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8029981C;
            }
            0x8029981C => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x8029984C;
                } else {
                    cur_pc = 0x80299824;
                }
            }
            0x80299824 => {
                cyc += 10;
                n.r[8] = 0x0u64;
                n.r[9] = 0x80u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0x0u64;
                n.r[11] = 0x80u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[11] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x80299874;
                } else {
                    cur_pc = 0x8029984C;
                }
            }
            0x8029984C => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0x0u64;
                n.r[13] = 0x2000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[13] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x2000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[14] as u32);
                cur_pc = 0x80299874;
            }
            0x80299874 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B04), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299BF8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299884; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299884 => {
                cyc += 19;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0x1Cu64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B02), n.r[25] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0x1Cu64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B01), n.r[8] as u8);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[9] = 0x1Cu64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B00), n.r[9] as u8);
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802998F0;
                } else {
                    cur_pc = 0x802998D0;
                }
            }
            0x802998D0 => {
                cyc += 6;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[8] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802998F0;
                } else {
                    cur_pc = 0x802998E8;
                }
            }
            0x802998E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802998F4;
                } else {
                    cur_pc = 0x802998F0;
                }
            }
            0x802998F0 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x802998F4;
            }
            0x802998F4 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299924; return;
                } else {
                    cur_pc = 0x802998FC;
                }
            }
            0x802998FC => {
                cyc += 10;
                n.r[10] = 0x0u64;
                n.r[11] = 0x80u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[11] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0x0u64;
                n.r[13] = 0x80u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[13] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029994C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299924; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299924(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299924 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x2000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0x0u64;
                n.r[25] = 0x2000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[25] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[24] as u32);
                cur_pc = 0x8029994C;
            }
            0x8029994C => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B04), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299BF8; return;
                } else {
                    cur_pc = 0x8029995C;
                }
            }
            0x8029995C => {
                cyc += 19;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = 0x35u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B02), n.r[8] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0x35u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B01), n.r[10] as u8);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0x35u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x35)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B00), n.r[11] as u8);
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802999C8; return;
                } else {
                    cur_pc = 0x802999A8;
                }
            }
            0x802999A8 => {
                cyc += 6;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x35)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[10] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802999C8; return;
                } else {
                    cur_pc = 0x802999C0;
                }
            }
            0x802999C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802999CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802999C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802999c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802999C8 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x802999CC;
            }
            0x802999CC => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x802999FC;
                } else {
                    cur_pc = 0x802999D4;
                }
            }
            0x802999D4 => {
                cyc += 10;
                n.r[12] = 0x0u64;
                n.r[13] = 0x80u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[13] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x80u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[15] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80299A24;
                } else {
                    cur_pc = 0x802999FC;
                }
            }
            0x802999FC => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0x0u64;
                n.r[25] = 0x2000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[25] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0x0u64;
                n.r[9] = 0x2000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[8] as u32);
                cur_pc = 0x80299A24;
            }
            0x80299A24 => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B04), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299BF8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299A34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299a34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299A34 => {
                cyc += 19;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = 0x7u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B02), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0x7u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B01), n.r[12] as u8);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0x7u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B00), n.r[13] as u8);
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80299AA0;
                } else {
                    cur_pc = 0x80299A80;
                }
            }
            0x80299A80 => {
                cyc += 6;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[12] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80299AA0;
                } else {
                    cur_pc = 0x80299A98;
                }
            }
            0x80299A98 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80299AA4;
                } else {
                    cur_pc = 0x80299AA0;
                }
            }
            0x80299AA0 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80299AA4;
            }
            0x80299AA4 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299AD4; return;
                } else {
                    cur_pc = 0x80299AAC;
                }
            }
            0x80299AAC => {
                cyc += 10;
                n.r[14] = 0x0u64;
                n.r[15] = 0x80u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0x0u64;
                n.r[25] = 0x80u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299AFC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299AD4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299ad4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299AD4 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0x0u64;
                n.r[9] = 0x2000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0x0u64;
                n.r[11] = 0x2000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[11] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[10] as u32);
                cur_pc = 0x80299AFC;
            }
            0x80299AFC => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B04), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299BF8; return;
                } else {
                    cur_pc = 0x80299B0C;
                }
            }
            0x80299B0C => {
                cyc += 19;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0x13u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B02), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0x13u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B01), n.r[14] as u8);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0x13u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x13)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B00), n.r[15] as u8);
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299B78; return;
                } else {
                    cur_pc = 0x80299B58;
                }
            }
            0x80299B58 => {
                cyc += 6;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x13)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[14] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299B78; return;
                } else {
                    cur_pc = 0x80299B70;
                }
            }
            0x80299B70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299B7C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299B78; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299b78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299B78 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80299B7C;
            }
            0x80299B7C => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x80299BAC;
                } else {
                    cur_pc = 0x80299B84;
                }
            }
            0x80299B84 => {
                cyc += 10;
                n.r[24] = 0x0u64;
                n.r[25] = 0x80u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[25] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0x0u64;
                n.r[9] = 0x80u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[9] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80299BD4;
                } else {
                    cur_pc = 0x80299BAC;
                }
            }
            0x80299BAC => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0x0u64;
                n.r[11] = 0x2000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AF4), n.r[11] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF0), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0x0u64;
                n.r[13] = 0x2000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6AFC), n.r[13] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6AF8), n.r[12] as u32);
                cur_pc = 0x80299BD4;
            }
            0x80299BD4 => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6B04), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x80299BF8;
                } else {
                    cur_pc = 0x80299BE4;
                }
            }
            0x80299BE4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x6B03)) as u64;
                n.r[31] = 0xFFFFFFFF80299BF8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD598)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80299BF8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299c0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299C0C => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x6B02)) as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x7424), n.r[14] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80299C20 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                cur_pc = 0x80299C28;
            }
            0x80299C28 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFF9)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x31u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299E00; return;
                } else {
                    cur_pc = 0x80299C40;
                }
            }
            0x80299C40 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x29DC)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80299C58 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7414), 0u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7410), 0u64 as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80299C78u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x8025B9D0; return;
            }
            0x80299C78 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299E00; return;
                } else {
                    cur_pc = 0x80299C80;
                }
            }
            0x80299C80 => {
                cyc += 9;
                n.r[24] = 0x9u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7414), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7410), 0u64 as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80299CA4u64;
                n.r[4] = 0x9u64;
                n.cycles = cyc; n.pc = 0x8025B9D0; return;
            }
            0x80299CA4 => {
                cyc += 5;
                n.r[25] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D4), n.r[25] as u8);
                n.r[31] = 0xFFFFFFFF80299CB8u64;
                n.r[4] = 0x8041u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299cb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299CB8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80299CC0u64;
                n.cycles = cyc; n.pc = 0x80295E50; return;
            }
            0x80299CC0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299E00; return;
                } else {
                    cur_pc = 0x80299CC8;
                }
            }
            0x80299CC8 => {
                cyc += 9;
                n.r[8] = 0xAu64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7414), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7410), 0u64 as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80299CECu64;
                n.r[4] = 0xAu64;
                n.cycles = cyc; n.pc = 0x8025B9D0; return;
            }
            0x80299CEC => {
                cyc += 5;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D4), n.r[9] as u8);
                n.r[31] = 0xFFFFFFFF80299D00u64;
                n.r[4] = 0x8042u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80299D00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80299D08u64;
                n.cycles = cyc; n.pc = 0x80295E50; return;
            }
            0x80299D08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299E00; return;
                } else {
                    cur_pc = 0x80299D10;
                }
            }
            0x80299D10 => {
                cyc += 9;
                n.r[10] = 0xBu64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7414), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7410), 0u64 as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80299D34u64;
                n.r[4] = 0xBu64;
                n.cycles = cyc; n.pc = 0x8025B9D0; return;
            }
            0x80299D34 => {
                cyc += 5;
                n.r[11] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D4), n.r[11] as u8);
                n.r[31] = 0xFFFFFFFF80299D48u64;
                n.r[4] = 0x8043u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80299D48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80299D50u64;
                n.cycles = cyc; n.pc = 0x80295E50; return;
            }
            0x80299D50 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299E00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299D58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299d58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299D58 => {
                cyc += 9;
                n.r[12] = 0xCu64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7414), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7410), 0u64 as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80299D7Cu64;
                n.r[4] = 0xCu64;
                n.cycles = cyc; n.pc = 0x8025B9D0; return;
            }
            0x80299D7C => {
                cyc += 5;
                n.r[13] = 0x3u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D4), n.r[13] as u8);
                n.r[31] = 0xFFFFFFFF80299D90u64;
                n.r[4] = 0x8044u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80299D90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80299D98u64;
                n.cycles = cyc; n.pc = 0x80295E50; return;
            }
            0x80299D98 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299E00; return;
                } else {
                    cur_pc = 0x80299DA0;
                }
            }
            0x80299DA0 => {
                cyc += 9;
                n.r[14] = 0xDu64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7414), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7410), 0u64 as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80299DC4u64;
                n.r[4] = 0xDu64;
                n.cycles = cyc; n.pc = 0x8025B9D0; return;
            }
            0x80299DC4 => {
                cyc += 5;
                n.r[15] = 0x9u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D4), n.r[15] as u8);
                n.r[31] = 0xFFFFFFFF80299DD8u64;
                n.r[4] = 0x8045u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80299DD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80299DE0u64;
                n.cycles = cyc; n.pc = 0x80295E50; return;
            }
            0x80299DE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299E00; return;
                } else {
                    cur_pc = 0x80299DE8;
                }
            }
            0x80299DE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80299DF0u64;
                n.cycles = cyc; n.pc = 0x8029A500; return;
            }
            0x80299DF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299E00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299DF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299df8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299DF8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80299E00u64;
                n.cycles = cyc; n.pc = 0x8025BB50; return;
            }
            0x80299E00 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80299E10 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF80299E20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802609D0; return;
            }
            0x80299E20 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFF9)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x31u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299F40; return;
                } else {
                    cur_pc = 0x80299E38;
                }
            }
            0x80299E38 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x2918)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80299E50 => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x5u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4B08), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299F40; return;
                } else {
                    cur_pc = 0x80299E7C;
                }
            }
            0x80299E7C => {
                cyc += 10;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0xEE)) as u64;
                n.r[25] = n.r[15] | 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[14] as u32).wrapping_add(0xEE), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299F40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299EA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299ea4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299EA4 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0xEE)) as u64;
                n.r[12] = n.r[11] | 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[10] as u32).wrapping_add(0xEE), n.r[12] as u8);
                if b_taken {
                    cur_pc = 0x80299F40;
                } else {
                    cur_pc = 0x80299ECC;
                }
            }
            0x80299ECC => {
                cyc += 10;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[14] as u32).wrapping_add(0xEE)) as u64;
                n.r[9] = n.r[8] | 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[14] as u32).wrapping_add(0xEE), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x80299F40;
                } else {
                    cur_pc = 0x80299EF4;
                }
            }
            0x80299EF4 => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[10] as u32).wrapping_add(0xEE)) as u64;
                n.r[15] = n.r[13] | 0x8u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[10] as u32).wrapping_add(0xEE), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x80299F40;
                } else {
                    cur_pc = 0x80299F1C;
                }
            }
            0x80299F1C => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[14] as u32).wrapping_add(0xEE)) as u64;
                n.r[11] = n.r[24] | 0x10u64;
                n.w8((n.r[14] as u32).wrapping_add(0xEE), n.r[11] as u8);
                cur_pc = 0x80299F40;
            }
            0x80299F40 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80299F94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80299F4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80299f4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299F4C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Eu64;
                n.r[31] = 0xFFFFFFFF80299F60u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80299F60 => {
                cyc += 13;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x6AF0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6AF4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x6B00)) as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7424), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x80299FC4;
                } else {
                    cur_pc = 0x80299F94;
                }
            }
            0x80299F94 => {
                cyc += 13;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6AF8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6AFC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x6B01)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7424), n.r[15] as u32);
                cur_pc = 0x80299FC4;
            }
            0x80299FC4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80299FD8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD5B4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80299FD8 => {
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

pub fn f_80299fe8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80299FE8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFF9)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x31u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A0E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029A00C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

