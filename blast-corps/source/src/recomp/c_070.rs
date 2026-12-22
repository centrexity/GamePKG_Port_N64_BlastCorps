// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8027300C {
            if v_pc < 0x80272758 {
                if v_pc < 0x802723A0 {
                    if v_pc < 0x802721A0 {
                        if v_pc >= 0x8027200C && v_pc <= 0x80272084 { f_8027200c(n); }
                        else                         if v_pc >= 0x80272098 && v_pc <= 0x80272118 { f_80272098(n); }
                        else                         if v_pc >= 0x80272120 && v_pc <= 0x80272120 { f_80272120(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802721A0 && v_pc <= 0x802721A0 { f_802721a0(n); }
                        else                         if v_pc >= 0x80272220 && v_pc <= 0x80272220 { f_80272220(n); }
                        else                         if v_pc >= 0x802722A0 && v_pc <= 0x802722A0 { f_802722a0(n); }
                        else                         if v_pc >= 0x80272320 && v_pc <= 0x80272354 { f_80272320(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80272570 {
                        if v_pc >= 0x802723A0 && v_pc <= 0x802723D4 { f_802723a0(n); }
                        else                         if v_pc >= 0x80272420 && v_pc <= 0x80272454 { f_80272420(n); }
                        else                         if v_pc >= 0x80272470 && v_pc <= 0x80272470 { f_80272470(n); }
                        else                         if v_pc >= 0x802724F0 && v_pc <= 0x80272528 { f_802724f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80272570 && v_pc <= 0x802725A8 { f_80272570(n); }
                        else                         if v_pc >= 0x802725F0 && v_pc <= 0x80272628 { f_802725f0(n); }
                        else                         if v_pc >= 0x80272658 && v_pc <= 0x80272658 { f_80272658(n); }
                        else                         if v_pc >= 0x802726D8 && v_pc <= 0x802726D8 { f_802726d8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80272B6C {
                    if v_pc < 0x80272958 {
                        if v_pc >= 0x80272758 && v_pc <= 0x80272758 { f_80272758(n); }
                        else                         if v_pc >= 0x802727D8 && v_pc <= 0x802727D8 { f_802727d8(n); }
                        else                         if v_pc >= 0x80272858 && v_pc <= 0x80272858 { f_80272858(n); }
                        else                         if v_pc >= 0x802728D8 && v_pc <= 0x802728D8 { f_802728d8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80272958 && v_pc <= 0x802729E8 { f_80272958(n); }
                        else                         if v_pc >= 0x802729F0 && v_pc <= 0x80272A60 { f_802729f0(n); }
                        else                         if v_pc >= 0x80272A70 && v_pc <= 0x80272AE0 { f_80272a70(n); }
                        else                         if v_pc >= 0x80272AE8 && v_pc <= 0x80272B68 { f_80272ae8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80272DE8 {
                        if v_pc >= 0x80272B6C && v_pc <= 0x80272BEC { f_80272b6c(n); }
                        else                         if v_pc >= 0x80272BFC && v_pc <= 0x80272C90 { f_80272bfc(n); }
                        else                         if v_pc >= 0x80272C98 && v_pc <= 0x80272D30 { f_80272c98(n); }
                        else                         if v_pc >= 0x80272D40 && v_pc <= 0x80272DE4 { f_80272d40(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80272DE8 && v_pc <= 0x80272E88 { f_80272de8(n); }
                        else                         if v_pc >= 0x80272E90 && v_pc <= 0x80272EB8 { f_80272e90(n); }
                        else                         if v_pc >= 0x80272ED8 && v_pc <= 0x80272F70 { f_80272ed8(n); }
                        else                         if v_pc >= 0x80272F78 && v_pc <= 0x80272FDC { f_80272f78(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8027379C {
                if v_pc < 0x802733C0 {
                    if v_pc < 0x80273228 {
                        if v_pc >= 0x8027300C && v_pc <= 0x80273078 { f_8027300c(n); }
                        else                         if v_pc >= 0x80273094 && v_pc <= 0x80273094 { f_80273094(n); }
                        else                         if v_pc >= 0x80273114 && v_pc <= 0x802731A4 { f_80273114(n); }
                        else                         if v_pc >= 0x802731AC && v_pc <= 0x80273224 { f_802731ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80273228 && v_pc <= 0x80273250 { f_80273228(n); }
                        else                         if v_pc >= 0x80273254 && v_pc <= 0x80273254 { f_80273254(n); }
                        else                         if v_pc >= 0x802732D4 && v_pc <= 0x802732D4 { f_802732d4(n); }
                        else                         if v_pc >= 0x80273340 && v_pc <= 0x80273340 { f_80273340(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80273580 {
                        if v_pc >= 0x802733C0 && v_pc <= 0x80273450 { f_802733c0(n); }
                        else                         if v_pc >= 0x80273458 && v_pc <= 0x802734D0 { f_80273458(n); }
                        else                         if v_pc >= 0x802734D4 && v_pc <= 0x802734FC { f_802734d4(n); }
                        else                         if v_pc >= 0x80273500 && v_pc <= 0x80273500 { f_80273500(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80273580 && v_pc <= 0x802735F4 { f_80273580(n); }
                        else                         if v_pc >= 0x80273628 && v_pc <= 0x802736A4 { f_80273628(n); }
                        else                         if v_pc >= 0x802736AC && v_pc <= 0x80273724 { f_802736ac(n); }
                        else                         if v_pc >= 0x8027372C && v_pc <= 0x80273794 { f_8027372c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80273C04 {
                    if v_pc < 0x802739EC {
                        if v_pc >= 0x8027379C && v_pc <= 0x8027381C { f_8027379c(n); }
                        else                         if v_pc >= 0x80273844 && v_pc <= 0x802738D4 { f_80273844(n); }
                        else                         if v_pc >= 0x802738DC && v_pc <= 0x80273950 { f_802738dc(n); }
                        else                         if v_pc >= 0x80273960 && v_pc <= 0x802739DC { f_80273960(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802739EC && v_pc <= 0x80273A38 { f_802739ec(n); }
                        else                         if v_pc >= 0x80273A3C && v_pc <= 0x80273AD0 { f_80273a3c(n); }
                        else                         if v_pc >= 0x80273AD4 && v_pc <= 0x80273B6C { f_80273ad4(n); }
                        else                         if v_pc >= 0x80273B70 && v_pc <= 0x80273BF4 { f_80273b70(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80273DEC {
                        if v_pc >= 0x80273C04 && v_pc <= 0x80273C40 { f_80273c04(n); }
                        else                         if v_pc >= 0x80273C44 && v_pc <= 0x80273CC8 { f_80273c44(n); }
                        else                         if v_pc >= 0x80273CF4 && v_pc <= 0x80273D30 { f_80273cf4(n); }
                        else                         if v_pc >= 0x80273D60 && v_pc <= 0x80273DE4 { f_80273d60(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80273DEC && v_pc <= 0x80273E6C { f_80273dec(n); }
                        else                         if v_pc >= 0x80273E94 && v_pc <= 0x80273F24 { f_80273e94(n); }
                        else                         if v_pc >= 0x80273F2C && v_pc <= 0x80273FA0 { f_80273f2c(n); }
                        else                         if v_pc >= 0x80273FB0 && v_pc <= 0x80273FE4 { f_80273fb0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8027200C || nxt > 0x80273FE4 { return; }
    }
}

pub fn f_8027200c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027200C => {
                cyc += 24;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x92)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3B30));
                n.fpu_mtc1(4, n.r[25] as u32);
                n.r[1] = 0x405E0000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x4040));
                n.fpu_d(2, 16, 8, 10);
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(1, 4, 18, 16);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(17, 0u32);
                n.fpu_d(0, 10, 4, 8);
                n.fpu_d(32, 18, 10, 0);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_d(60, 0, 6, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80272084;
                } else {
                    cur_pc = 0x8027206C;
                }
            }
            0x8027206C => {
                cyc += 6;
                n.fpu_mtc1(5, 0u32);
                n.fpu_mtc1(4, 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(32, 8, 4, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x4034));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272098; return;
                } else {
                    cur_pc = 0x80272084;
                }
            }
            0x80272084 => {
                cyc += 6;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x6C));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(33, 18, 10, 0);
                n.fpu_d(32, 16, 18, 0);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x4034));
                n.cycles = cyc; n.pc = 0x80272098; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272098(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272098 => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_mtc1(7, 0u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(7, 8, 4, 0);
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(60, 0, 10, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802720D4;
                } else {
                    cur_pc = 0x802720BC;
                }
            }
            0x802720BC => {
                cyc += 6;
                n.fpu_mtc1(19, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(32, 16, 18, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x4030));
                if b_taken {
                    cur_pc = 0x802720EC;
                } else {
                    cur_pc = 0x802720D4;
                }
            }
            0x802720D4 => {
                cyc += 7;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x6C));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(7, 8, 4, 0);
                n.fpu_s(33, 6, 8, 0);
                n.fpu_d(32, 10, 6, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x4030));
                cur_pc = 0x802720EC;
            }
            0x802720EC => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x4034));
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.fpu_s(13, 16, 18, 0);
                n.r[9] = n.fpu_mfc1(16);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272120; return;
                } else {
                    cur_pc = 0x80272118;
                }
            }
            0x80272118 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802729E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80272120; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272120(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272120 => {
                cyc += 33;
                n.fpu_mtc1(4, n.r[7] as u32);
                n.r[1] = 0x40A00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_w(33, 8, 4);
                n.fpu_mtc1(6, 0u32);
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(1, 10, 8, 6);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x403B)) as u64;
                n.fpu_d(2, 16, 10, 18);
                n.fpu_mtc1(10, 0u32);
                n.r[24] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x403B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_d(32, 4, 16, 0);
                n.fpu_mtc1(16, 0u32);
                n.r[10] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x4038));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x4034));
                n.r[1] = 0x40100000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_s(33, 6, 8, 0);
                n.r[1] = 0x3FF00000u64;
                n.fpu_d(2, 18, 6, 10);
                n.cycles = cyc; n.pc = 0x802721A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802721a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802721A0 => {
                cyc += 33;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[12] as u32);
                n.r[13] = 0xFFFFFFFFB6000000u64;
                n.r[11] = 0x204u64;
                n.fpu_d(1, 4, 18, 16);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(13, 8, 4, 0);
                n.fpu_mtc1(4, 0u32);
                n.r[14] = n.fpu_mfc1(8);
                n.w16((n.r[1] as u32).wrapping_sub(0x57BE), n.r[14] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x4034));
                n.r[1] = 0x40100000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_s(33, 10, 6, 0);
                n.r[1] = 0x3FF00000u64;
                n.fpu_d(2, 16, 10, 18);
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.fpu_d(1, 8, 16, 4);
                n.fpu_d(13, 6, 8, 0);
                n.r[8] = n.fpu_mfc1(6);
                n.w16((n.r[1] as u32).wrapping_sub(0x57AE), n.r[8] as u16);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB7000000u64;
                n.cycles = cyc; n.pc = 0x80272220; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272220(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272220 => {
                cyc += 33;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBB000000u64;
                n.r[14] = n.r[14] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80000000u64;
                n.r[25] = n.r[25] | 0x8000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFC240000u64;
                n.r[24] = n.r[24] | 0xA3FFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = 0x1FFC0000u64;
                n.r[9] = n.r[9] | 0x9238u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802722A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802722a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802722A0 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.r[12] = n.r[12] | 0x1402u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = 0x100000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB9000000u64;
                n.r[9] = n.r[9] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = 0xF0A0000u64;
                n.r[10] = n.r[10] | 0x4000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.r[15] = n.r[15] | 0xC02u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80272320; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272320(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272320 => {
                cyc += 14;
                n.w32(n.r[8] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = 0x2000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), 0u32);
                cur_pc = 0x80272354;
            }
            0x80272354 => {
                cyc += 20;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFA280)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.r[24] = 0xFFFFFFFFFD100000u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802723A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802723a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802723A0 => {
                cyc += 14;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE8000000u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                cur_pc = 0x802723D4;
            }
            0x802723D4 => {
                cyc += 20;
                n.r[13] = 0x7000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x1FFu64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.r[11] = n.r[10] | n.r[1];
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE6000000u64;
                n.r[12] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[15] = 0x73F0000u64;
                n.r[15] = n.r[15] | 0xF100u64;
                n.cycles = cyc; n.pc = 0x80272420; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272420(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272420 => {
                cyc += 14;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                cur_pc = 0x80272454;
            }
            0x80272454 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272354; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80272470; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272470(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272470 => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[10] = 0x1030000u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[1] = n.r[1] | 0x100u64;
                n.r[12] = ((n.r[5] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = 0x1020000u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[1] = n.r[1] | 0x1C0u64;
                n.r[8] = ((n.r[5] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE8000000u64;
                n.r[25] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802724F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802724f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802724F0 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x1001u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), 0u32);
                cur_pc = 0x80272528;
            }
            0x80272528 => {
                cyc += 19;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFA280)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80272570; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272570(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272570 => {
                cyc += 15;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x78)) as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[24] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x7u64;
                n.r[12] = ((n.r[10] as u32) << 21) as i32 as i64 as u64;
                n.r[13] = n.r[12] | n.r[1];
                n.r[1] = 0x100000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = n.r[13] | n.r[1];
                n.r[14] = n.r[15] | 0x1000u64;
                n.r[25] = n.r[24] & 0x1FFu64;
                n.r[8] = n.r[14] | n.r[25];
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                cur_pc = 0x802725A8;
            }
            0x802725A8 => {
                cyc += 19;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0x10000u64;
                n.r[11] = n.r8((n.r[15] as u32).wrapping_add(0xB)) as u64;
                n.r[12] = n.r[10] & 0x7u64;
                n.r[13] = ((n.r[12] as u32) << 24) as i32 as i64 as u64;
                n.r[24] = n.r[11] & 0x3u64;
                n.r[14] = n.r[24] & 0x3u64;
                n.r[25] = ((n.r[14] as u32) << 18) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[15] as u32).wrapping_add(0xA)) as u64;
                n.r[8] = n.r[13] | n.r[25];
                n.r[1] = n.r[1] | 0x4000u64;
                n.r[9] = n.r[8] | n.r[1];
                n.r[12] = n.r[10] & 0xFu64;
                n.r[13] = n.r[14] & 0x3u64;
                n.r[25] = n.r[13] & 0x3u64;
                n.r[11] = ((n.r[12] as u32) << 10) as i32 as i64 as u64;
                n.r[24] = n.r[9] | n.r[11];
                n.r[8] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802725F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802725f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802725F0 => {
                cyc += 15;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = n.r[24] | n.r[8];
                n.r[9] = n.r[10] | 0x50u64;
                n.r[11] = n.r[9] | n.r[12];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF2000000u64;
                n.r[1] = 0x70000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                cur_pc = 0x80272628;
            }
            0x80272628 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0xC000u64;
                n.r[10] = n.r[8] & 0x7u64;
                n.r[9] = ((n.r[10] as u32) << 24) as i32 as i64 as u64;
                n.r[12] = n.r[9] | n.r[1];
                n.r[11] = n.r[12] | 0x7Cu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272528; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80272658; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272658(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272658 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[25] as u32).wrapping_add(0x8)) as u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x4038));
                n.r[1] = 0x41800000u64;
                n.r[10] = ((n.r[8] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[10] as u32);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[12] = 0x1u64;
                n.fpu_w(32, 8, 4);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x403B)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.fpu_s(0, 16, 10, 18);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3B28));
                n.r[1] = 0x40400000u64;
                n.r[8] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.fpu_s(3, 6, 16, 8);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x403B)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x403B)) as u64;
                n.r[13] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x68));
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x8)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x403B)) as u64;
                n.r[11] = ((n.r[12] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[11] as u32);
                n.r[12] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802726D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802726d8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802726D8 => {
                cyc += 33;
                n.fpu_w(32, 4, 18);
                n.r[9] = 0x1u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x403B)) as u64;
                n.fpu_s(33, 16, 4, 0);
                n.fpu_s(33, 4, 6, 0);
                n.fpu_d(3, 8, 10, 16);
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(11, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_d(2, 16, 4, 10);
                n.fpu_d(32, 18, 8, 0);
                n.fpu_d(13, 8, 16, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x68));
                n.r[14] = n.fpu_mfc1(8);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(0, 4, 18, 6);
                n.w16((n.r[1] as u32).wrapping_sub(0x57D8), n.r[14] as u16);
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_s(33, 10, 4, 0);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_d(2, 8, 10, 16);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 4, 6, 0);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_d(13, 18, 8, 0);
                n.cycles = cyc; n.pc = 0x80272758; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272758(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272758 => {
                cyc += 33;
                n.r[10] = n.fpu_mfc1(18);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x68));
                n.w16((n.r[1] as u32).wrapping_sub(0x57C8), n.r[10] as u16);
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_d(2, 16, 4, 10);
                n.fpu_s(0, 4, 18, 6);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                n.fpu_s(33, 10, 4, 0);
                n.fpu_d(13, 8, 16, 0);
                n.fpu_mtc1(16, 0u32);
                n.r[11] = n.fpu_mfc1(8);
                n.w16((n.r[1] as u32).wrapping_sub(0x57B8), n.r[11] as u16);
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_d(2, 8, 10, 16);
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x403B)) as u64;
                n.fpu_d(13, 18, 8, 0);
                n.r[8] = n.fpu_mfc1(18);
                n.w16((n.r[1] as u32).wrapping_sub(0x57A8), n.r[8] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x4034));
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x9)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x802727D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802727d8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802727D8 => {
                cyc += 33;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x4040));
                n.r[15] = ((n.r[9] as u32) << (n.r[12] as u32 & 31)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[15] as u32);
                n.fpu_s(1, 10, 6, 4);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x4030));
                n.fpu_w(32, 4, 18);
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0x40400000u64;
                n.fpu_s(1, 8, 10, 16);
                n.r[9] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.fpu_s(33, 16, 6, 0);
                n.fpu_s(3, 10, 8, 4);
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x403B)) as u64;
                n.fpu_d(1, 8, 16, 18);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x64));
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x9)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x403B)) as u64;
                n.r[14] = ((n.r[13] as u32) << (n.r[11] as u32 & 31)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[14] as u32);
                n.r[13] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.r[11] = 0x4300000u64;
                n.r[11] = n.r[11] | 0x40u64;
                n.fpu_s(33, 16, 6, 0);
                n.fpu_s(33, 6, 10, 0);
                n.cycles = cyc; n.pc = 0x80272858; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272858(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272858 => {
                cyc += 33;
                n.fpu_d(3, 18, 8, 16);
                n.fpu_mtc1(8, 0u32);
                n.fpu_mtc1(9, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_d(2, 16, 6, 8);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_d(13, 18, 16, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x64));
                n.r[8] = n.fpu_mfc1(18);
                n.fpu_s(33, 10, 4, 0);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x5C));
                n.w16((n.r[1] as u32).wrapping_sub(0x57D6), n.r[8] as u16);
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x64));
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_d(2, 8, 10, 6);
                n.fpu_s(1, 10, 18, 4);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x64));
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.fpu_s(33, 6, 10, 0);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x5C));
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFA820)) as i32 as i64 as u64;
                n.fpu_d(13, 16, 8, 0);
                n.fpu_mtc1(8, 0u32);
                n.r[15] = n.fpu_mfc1(16);
                n.w16((n.r[1] as u32).wrapping_sub(0x57C6), n.r[15] as u16);
                n.cycles = cyc; n.pc = 0x802728D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802728d8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802728D8 => {
                cyc += 33;
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_d(2, 16, 6, 8);
                n.fpu_s(1, 6, 4, 10);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 6, 0);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.fpu_d(13, 18, 16, 0);
                n.fpu_mtc1(16, 0u32);
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                n.r[14] = n.fpu_mfc1(18);
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x57B6), n.r[14] as u16);
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_d(2, 18, 8, 16);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.fpu_d(13, 4, 18, 0);
                n.r[9] = n.fpu_mfc1(4);
                n.w16((n.r[1] as u32).wrapping_sub(0x57A6), n.r[9] as u16);
                n.w32(n.r[24] as u32, n.r[11] as u32);
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x403B)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80272958; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272958(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272958 => {
                cyc += 33;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.r[9] = 0xA14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = 0xA0000u64;
                n.r[14] = n.r[14] | 0x141Eu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w32(n.r[29] as u32, n.r[15] as u32);
                n.r[24] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[11] as u32);
                n.r[25] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                cur_pc = 0x802729D8;
            }
            0x802729D8 => {
                cyc += 5;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x403B)) as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[12] = n.r[8] ^ 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x403B), n.r[12] as u8);
                cur_pc = 0x802729E8;
            }
            0x802729E8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802729f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802729F0 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF803C0000u64;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x18E8)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x18E0)) as u64;
                cur_pc = 0x80272A00;
            }
            0x80272A00 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.multu(n.r[14] as u32, n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[24] = n.lo;
                n.fpu_mtc1(4, n.r[24] as u32);
                let b_taken = (n.r[24] as i64) >= 0;
                n.fpu_w(32, 6, 4);
                if b_taken {
                    cur_pc = 0x80272A38;
                } else {
                    cur_pc = 0x80272A28;
                }
            }
            0x80272A28 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 6, 6, 8);
                cur_pc = 0x80272A38;
            }
            0x80272A38 => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF803C0000u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x18E4)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x18DE)) as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x28));
                n.multu(n.r[25] as u32, n.r[8] as u32);
                n.r[9] = n.lo;
                n.fpu_mtc1(10, n.r[9] as u32);
                let b_taken = (n.r[9] as i64) >= 0;
                n.fpu_w(32, 16, 10);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272A70; return;
                } else {
                    cur_pc = 0x80272A60;
                }
            }
            0x80272A60 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 18);
                n.cycles = cyc; n.pc = 0x80272A70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272a70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272A70 => {
                cyc += 11;
                n.fpu_s(0, 4, 16, 6);
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[16] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(3, 10, 4, 8);
                n.r[10] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x403C), n.r[10] as u8);
                n.r[1] = if (n.r[16] as i64) < (65i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x28));
                if b_taken {
                    cur_pc = 0x80272AC8;
                } else {
                    cur_pc = 0x80272A9C;
                }
            }
            0x80272A9C => {
                cyc += 3;
                n.r[1] = 0x100u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x800u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272B14; return;
                } else {
                    cur_pc = 0x80272AA8;
                }
            }
            0x80272AA8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272AF0; return;
                } else {
                    cur_pc = 0x80272AB0;
                }
            }
            0x80272AB0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272AF0; return;
                } else {
                    cur_pc = 0x80272AB8;
                }
            }
            0x80272AB8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272B14; return;
                } else {
                    cur_pc = 0x80272AC0;
                }
            }
            0x80272AC0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272B38; return;
                } else {
                    cur_pc = 0x80272AC8;
                }
            }
            0x80272AC8 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272AF0; return;
                } else {
                    cur_pc = 0x80272AD0;
                }
            }
            0x80272AD0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272AF0; return;
                } else {
                    cur_pc = 0x80272AD8;
                }
            }
            0x80272AD8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272AF0; return;
                } else {
                    cur_pc = 0x80272AE0;
                }
            }
            0x80272AE0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x40u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272B14; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80272AE8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272ae8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272AE8 => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    cur_pc = 0x80272B38;
                } else {
                    cur_pc = 0x80272AF0;
                }
            }
            0x80272AF0 => {
                cyc += 9;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x28));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3B20));
                n.fpu_s(33, 6, 16, 0);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(3, 4, 18, 6);
                n.fpu_d(32, 8, 4, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x4040));
                if b_taken {
                    cur_pc = 0x80272B44;
                } else {
                    cur_pc = 0x80272B14;
                }
            }
            0x80272B14 => {
                cyc += 9;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x28));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3B18));
                n.fpu_s(33, 18, 16, 0);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(3, 6, 10, 18);
                n.fpu_d(32, 4, 6, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x4040));
                if b_taken {
                    cur_pc = 0x80272B44;
                } else {
                    cur_pc = 0x80272B38;
                }
            }
            0x80272B38 => {
                cyc += 4;
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x4040));
                cur_pc = 0x80272B44;
            }
            0x80272B44 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as u64;
                n.r[1] = 0x34u64;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x3Bu64;
                if b_taken {
                    cur_pc = 0x80272B68;
                } else {
                    cur_pc = 0x80272B54;
                }
            }
            0x80272B54 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x26u64;
                if b_taken {
                    cur_pc = 0x80272B68;
                } else {
                    cur_pc = 0x80272B5C;
                }
            }
            0x80272B5C => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x11u64;
                if b_taken {
                    cur_pc = 0x80272B68;
                } else {
                    cur_pc = 0x80272B64;
                }
            }
            0x80272B64 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272B84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80272B6C; return;
                }
            }
            0x80272B68 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x80272B6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272b6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272B6C => {
                cyc += 7;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x4040));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(0, 18, 16, 10);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x4040));
                cur_pc = 0x80272B84;
            }
            0x80272B84 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                cur_pc = 0x80272B88;
            }
            0x80272B88 => {
                cyc += 25;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x36)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80272BE8;
            }
            0x80272BE8 => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_sub(0x5D7C), n.r[12] as u32);
                cur_pc = 0x80272BEC;
            }
            0x80272BEC => {
                cyc += 4;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x5D80)) as i16 as i64 as u64;
                n.r[14] = n.r[15] & 0xFFFFu64;
                let b_taken = n.r[14] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272C10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80272BFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272bfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272BFC => {
                cyc += 3;
                n.r[4] = n.r[15] & 0xFFFFu64;
                n.r[31] = 0xFFFFFFFF80272C08u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x802A0B00; return;
            }
            0x80272C08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80272C18;
                } else {
                    cur_pc = 0x80272C10;
                }
            }
            0x80272C10 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x403C), 0u64 as u8);
                cur_pc = 0x80272C18;
            }
            0x80272C18 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272B88; return;
                } else {
                    cur_pc = 0x80272C2C;
                }
            }
            0x80272C2C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80272C40 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80272C50 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_sub(0x3CA0), 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80272C5C => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x6778)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3CA0)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                let b_taken = n.r[15] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272C98; return;
                } else {
                    cur_pc = 0x80272C90;
                }
            }
            0x80272C90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80272C98u64;
                n.cycles = cyc; n.pc = 0x802A0700; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272c98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272C98 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272EB8; return;
                } else {
                    cur_pc = 0x80272CB8;
                }
            }
            0x80272CB8 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80272D1C;
                } else {
                    cur_pc = 0x80272CC4;
                }
            }
            0x80272CC4 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80272CD4u64;
                n.r[5] = 0x10u64;
                n.cycles = cyc; n.pc = 0x80257490; return;
            }
            0x80272CD4 => {
                cyc += 12;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16(n.r[15] as u32) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF80272D04u64;
                n.r[5] = n.r[25];
                n.cycles = cyc; n.pc = 0x802A0EE0; return;
            }
            0x80272D04 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80272D30;
                } else {
                    cur_pc = 0x80272D1C;
                }
            }
            0x80272D1C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80272D2Cu64;
                n.r[5] = 0x10u64;
                n.cycles = cyc; n.pc = 0x80257490; return;
            }
            0x80272D2C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                cur_pc = 0x80272D30;
            }
            0x80272D30 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x4F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272DB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80272D40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272d40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272D40 => {
                cyc += 22;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x4F)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.multu(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4020), n.r[10] as u32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16(n.r[13] as u32) as u64;
                n.r[31] = 0xFFFFFFFF80272D98u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0B00; return;
            }
            0x80272D98 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x4F)) as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80272D40; return; }
                    cur_pc = 0x80272D40;
                } else {
                    cur_pc = 0x80272DB0;
                }
            }
            0x80272DB0 => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x4F)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3E20), n.r[24] as u8);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x53)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r[12] & 0x4u64;
                let b_taken = n.r[14] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3DE0), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272E5C; return;
                } else {
                    cur_pc = 0x80272DE4;
                }
            }
            0x80272DE4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.cycles = cyc; n.pc = 0x80272DE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272de8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272DE8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x80272DEC;
            }
            0x80272DEC => {
                cyc += 23;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[10] as u32) << 9) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3C98), n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80272DEC; return; }
                    cur_pc = 0x80272DEC;
                } else {
                    cur_pc = 0x80272E48;
                }
            }
            0x80272E48 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80272DE8; return; }
                    cur_pc = 0x80272DE8;
                } else {
                    cur_pc = 0x80272E5C;
                }
            }
            0x80272E5C => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x54));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[12] as u32);
                let b_taken = n.r[14] == 0u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x3DA0));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272E90; return;
                } else {
                    cur_pc = 0x80272E88;
                }
            }
            0x80272E88 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272E94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80272E90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272e90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272E90 => {
                cyc += 2;
                n.r[16] = 0x1u64;
                cur_pc = 0x80272E94;
            }
            0x80272E94 => {
                cyc += 9;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272CB8; return;
                } else {
                    cur_pc = 0x80272EB8;
                }
            }
            0x80272EB8 => {
                cyc += 8;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_sub(0x3CA0), n.r[11] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272ed8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272ED8 => {
                cyc += 30;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[5] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x120));
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x3DA0));
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x11F)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.fpu_s(2, 8, 4, 6);
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[4] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3E20)) as u64;
                n.r[10] = n.r[9] & 0x8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[16] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x120));
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[14] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0xFF), n.r[15] as u8);
                let b_taken = n.r[10] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272F78; return;
                } else {
                    cur_pc = 0x80272F50;
                }
            }
            0x80272F50 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x14u64;
                n.divu(n.r[11] as u32, n.r[1] as u32);
                n.r[12] = n.hi;
                n.r[1] = if n.r[12] < 0x7u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80272F78; return;
                } else {
                    cur_pc = 0x80272F70;
                }
            }
            0x80272F70 => {
                cyc += 3;
                n.r[13] = ((n.r[15] as u32) >> 1) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xFF), n.r[13] as u8);
                n.cycles = cyc; n.pc = 0x80272F78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80272f78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80272F78 => {
                cyc += 16;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3DE0)) as u64;
                n.r[12] = n.r[11] & 0x4u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273034; return;
                } else {
                    cur_pc = 0x80272FB8;
                }
            }
            0x80272FB8 => {
                cyc += 9;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x120));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 16, 10, 0);
                n.fpu_d(60, 0, 18, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027300C; return;
                } else {
                    cur_pc = 0x80272FDC;
                }
            }
            0x80272FDC => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.r[14] = n.r[14] | 0xC02u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[24] = 0x2000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273034; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027300C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027300c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027300C => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.r[11] = n.r[11] | 0xC02u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80273034;
            }
            0x80273034 => {
                cyc += 8;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x104), 0u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3DE0)) as u64;
                n.r[25] = n.r[14] & 0x8u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8027305C;
                } else {
                    cur_pc = 0x80273054;
                }
            }
            0x80273054 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80273060;
                } else {
                    cur_pc = 0x8027305C;
                }
            }
            0x8027305C => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80273060;
            }
            0x80273060 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274290; return;
                } else {
                    cur_pc = 0x80273078;
                }
            }
            0x80273078 => {
                cyc += 7;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3DE0)) as u64;
                n.r[12] = n.r[11] & 0x2u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273340; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80273094; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273094(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273094 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFD180000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4020)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5180000u64;
                n.r[1] = 0x7040000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE6000000u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r[24] & 0xFu64;
                n.r[11] = ((n.r[10] as u32) << 14) as i32 as i64 as u64;
                n.r[12] = n.r[11] | n.r[1];
                n.cycles = cyc; n.pc = 0x80273114; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273114(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273114 => {
                cyc += 24;
                n.r[15] = n.r[12] | 0x200u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[11] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027317C;
                } else {
                    cur_pc = 0x80273174;
                }
            }
            0x80273174 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = n.r[8];
                if b_taken {
                    cur_pc = 0x80273180;
                } else {
                    cur_pc = 0x8027317C;
                }
            }
            0x8027317C => {
                cyc += 2;
                n.r[18] = 0x7FFu64;
                cur_pc = 0x80273180;
            }
            0x80273180 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[11] = ((n.r[10] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8027319C;
                } else {
                    cur_pc = 0x80273194;
                }
            }
            0x80273194 => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x8027319C;
            }
            0x8027319C => {
                cyc += 2;
                let b_taken = (n.r[11] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802731AC; return;
                } else {
                    cur_pc = 0x802731A4;
                }
            }
            0x802731A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802731D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802731AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802731ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802731AC => {
                cyc += 7;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                n.r[17] = n.r[12];
                n.r[15] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[17] = n.r[15];
                let b_taken = (n.r[17] as i64) >= 0;
                n.r[13] = ((n.r[17] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802731D0;
                } else {
                    cur_pc = 0x802731C8;
                }
            }
            0x802731C8 => {
                cyc += 3;
                n.r[1] = ((n.r[17] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802731D0;
            }
            0x802731D0 => {
                cyc += 2;
                n.r[17] = n.r[13];
                cur_pc = 0x802731D4;
            }
            0x802731D4 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[9] = ((n.r[8] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802731F0;
                } else {
                    cur_pc = 0x802731E8;
                }
            }
            0x802731E8 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802731F0;
            }
            0x802731F0 => {
                cyc += 2;
                let b_taken = (n.r[9] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80273200;
                } else {
                    cur_pc = 0x802731F8;
                }
            }
            0x802731F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273228; return;
                } else {
                    cur_pc = 0x80273200;
                }
            }
            0x80273200 => {
                cyc += 7;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[16] as u32) << 5) as i32 as i64 as u64;
                n.r[16] = n.r[24];
                n.r[10] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = n.r[10];
                let b_taken = (n.r[16] as i64) >= 0;
                n.r[11] = ((n.r[16] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80273224;
                } else {
                    cur_pc = 0x8027321C;
                }
            }
            0x8027321C => {
                cyc += 3;
                n.r[1] = ((n.r[16] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80273224;
            }
            0x80273224 => {
                cyc += 2;
                n.r[16] = n.r[11];
                n.cycles = cyc; n.pc = 0x80273228; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273228(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273228 => {
                cyc += 4;
                n.r[12] = ((n.r[17] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[12] as i32, n.r[16] as i32);
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8027323C;
                } else {
                    cur_pc = 0x80273238;
                }
            }
            0x80273238 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80273238); return;
            }
            0x8027323C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[16] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273254; return;
                } else {
                    cur_pc = 0x80273248;
                }
            }
            0x80273248 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273254; return;
                } else {
                    cur_pc = 0x80273250;
                }
            }
            0x80273250 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80273250); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273254(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273254 => {
                cyc += 33;
                n.r[14] = n.r[18] & 0xFFFu64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[15] = n.lo;
                n.r[13] = n.r[15] & 0xFFFu64;
                n.r[8] = n.r[25] | n.r[1];
                n.r[9] = n.r[13] | n.r[8];
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFFF5180000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[11] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[25] as u32);
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & 0x1FFu64;
                n.r[15] = ((n.r[12] as u32) << 9) as i32 as i64 as u64;
                n.r[14] = n.r[15] | n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802732D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802732d4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802732D4 => {
                cyc += 27;
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[1] = 0x40000u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0xFu64;
                n.r[24] = ((n.r[9] as u32) << 14) as i32 as i64 as u64;
                n.r[10] = n.r[24] | n.r[1];
                n.r[11] = n.r[10] | 0x200u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[14] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r[10] & 0xFFFu64;
                n.r[12] = ((n.r[11] as u32) << 12) as i32 as i64 as u64;
                n.r[15] = n.r[12] | 0x7Cu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802735E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80273340; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273340(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273340 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFD100000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[13] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4020)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF5100000u64;
                n.r[1] = 0x7040000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[8] as u32);
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE6000000u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0xFu64;
                n.r[15] = ((n.r[12] as u32) << 14) as i32 as i64 as u64;
                n.r[14] = n.r[15] | n.r[1];
                n.cycles = cyc; n.pc = 0x802733C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802733c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802733C0 => {
                cyc += 24;
                n.r[25] = n.r[14] | 0x200u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80273428;
                } else {
                    cur_pc = 0x80273420;
                }
            }
            0x80273420 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = n.r[24];
                if b_taken {
                    cur_pc = 0x8027342C;
                } else {
                    cur_pc = 0x80273428;
                }
            }
            0x80273428 => {
                cyc += 2;
                n.r[18] = 0x7FFu64;
                cur_pc = 0x8027342C;
            }
            0x8027342C => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[15] = ((n.r[12] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80273448;
                } else {
                    cur_pc = 0x80273440;
                }
            }
            0x80273440 => {
                cyc += 3;
                n.r[1] = ((n.r[12] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80273448;
            }
            0x80273448 => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273458; return;
                } else {
                    cur_pc = 0x80273450;
                }
            }
            0x80273450 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273480; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80273458; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273458(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273458 => {
                cyc += 7;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                n.r[17] = n.r[14];
                n.r[25] = ((n.r[17] as u32) << 1) as i32 as i64 as u64;
                n.r[17] = n.r[25];
                let b_taken = (n.r[17] as i64) >= 0;
                n.r[13] = ((n.r[17] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8027347C;
                } else {
                    cur_pc = 0x80273474;
                }
            }
            0x80273474 => {
                cyc += 3;
                n.r[1] = ((n.r[17] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x8027347C;
            }
            0x8027347C => {
                cyc += 2;
                n.r[17] = n.r[13];
                cur_pc = 0x80273480;
            }
            0x80273480 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[11] = ((n.r[24] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8027349C;
                } else {
                    cur_pc = 0x80273494;
                }
            }
            0x80273494 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x8027349C;
            }
            0x8027349C => {
                cyc += 2;
                let b_taken = (n.r[11] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802734AC;
                } else {
                    cur_pc = 0x802734A4;
                }
            }
            0x802734A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802734D4; return;
                } else {
                    cur_pc = 0x802734AC;
                }
            }
            0x802734AC => {
                cyc += 7;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[16] as u32) << 5) as i32 as i64 as u64;
                n.r[16] = n.r[10];
                n.r[12] = ((n.r[16] as u32) << 1) as i32 as i64 as u64;
                n.r[16] = n.r[12];
                let b_taken = (n.r[16] as i64) >= 0;
                n.r[15] = ((n.r[16] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802734D0;
                } else {
                    cur_pc = 0x802734C8;
                }
            }
            0x802734C8 => {
                cyc += 3;
                n.r[1] = ((n.r[16] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802734D0;
            }
            0x802734D0 => {
                cyc += 2;
                n.r[16] = n.r[15];
                n.cycles = cyc; n.pc = 0x802734D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802734d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802734D4 => {
                cyc += 4;
                n.r[14] = ((n.r[17] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[14] as i32, n.r[16] as i32);
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x802734E8;
                } else {
                    cur_pc = 0x802734E4;
                }
            }
            0x802734E4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802734E4); return;
            }
            0x802734E8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[16] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273500; return;
                } else {
                    cur_pc = 0x802734F4;
                }
            }
            0x802734F4 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273500; return;
                } else {
                    cur_pc = 0x802734FC;
                }
            }
            0x802734FC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802734FC); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273500(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273500 => {
                cyc += 33;
                n.r[8] = n.r[18] & 0xFFFu64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[25] = n.lo;
                n.r[13] = n.r[25] & 0xFFFu64;
                n.r[24] = n.r[9] | n.r[1];
                n.r[11] = n.r[13] | n.r[24];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[9] as u32);
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = n.r[15] & 0x1FFu64;
                n.r[25] = ((n.r[14] as u32) << 9) as i32 as i64 as u64;
                n.r[8] = n.r[25] | n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80273580; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273580(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273580 => {
                cyc += 27;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[1] = 0x40000u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = n.r[24] & 0xFu64;
                n.r[10] = ((n.r[11] as u32) << 14) as i32 as i64 as u64;
                n.r[12] = n.r[10] | n.r[1];
                n.r[15] = n.r[12] | 0x200u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[8] as u32);
                n.w32(n.r[13] as u32, n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r[12] & 0xFFFu64;
                n.r[14] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[25] = n.r[14] | 0x7Cu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                cur_pc = 0x802735E8;
            }
            0x802735E8 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x11F)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273BF4; return;
                } else {
                    cur_pc = 0x802735F4;
                }
            }
            0x802735F4 => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x11F)) as u64;
                n.r[14] = n.r[15] & 0x4u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273670; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80273628; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273628(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273628 => {
                cyc += 18;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[8] as u32);
                n.w32(n.r[13] as u32, n.r[9] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[11] = n.r[24] & 0xFFu64;
                n.r[10] = ((n.r[11] as u32) << 24) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r[10] | n.r[12];
                n.r[14] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = n.r[15] | n.r[14];
                n.r[8] = n.r[25] | 0xFFu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802736AC; return;
                } else {
                    cur_pc = 0x80273670;
                }
            }
            0x80273670 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[24] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x11B)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[15] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802736A4;
                } else {
                    cur_pc = 0x8027369C;
                }
            }
            0x8027369C => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x802736A4;
            }
            0x802736A4 => {
                cyc += 3;
                n.r[14] = n.r[15] & 0xFFu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802736AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802736ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802736AC => {
                cyc += 29;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x120));
                n.fpu_mtc1(10, n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 4, 6);
                n.r[12] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[10] as u32);
                n.fpu_w(32, 16, 10);
                n.r[12] = n.r[12] | 0x31Du64;
                n.r[15] = 0x500000u64;
                n.r[15] = n.r[15] | 0x4240u64;
                n.r[9] = 0xFFFFFFFFFCFF0000u64;
                n.r[9] = n.r[9] | 0x97FFu64;
                n.fpu_s(0, 18, 16, 8);
                n.r[24] = 0xFFFFFFFFFF2D0000u64;
                n.r[24] = n.r[24] | 0xFEFFu64;
                n.fpu_s(13, 4, 18, 0);
                n.r[13] = n.fpu_mfc1(4);
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[13] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                cur_pc = 0x8027371C;
            }
            0x8027371C => {
                cyc += 3;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                cur_pc = 0x80273724;
            }
            0x80273724 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027372C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027372c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027372C => {
                cyc += 11;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[8] as u32);
                n.w32(n.r[13] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3DE0)) as u64;
                n.r[15] = n.r[11] & 0x4u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027379C; return;
                } else {
                    cur_pc = 0x80273758;
                }
            }
            0x80273758 => {
                cyc += 15;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x120));
                n.r[9] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[5] = n.r[12];
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x112)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x116)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF80273794u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.cycles = cyc; n.pc = 0x802742D8; return;
            }
            0x80273794 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273BF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027379C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027379c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027379C => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x116)) as i16 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[9] as u32);
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x120));
                n.fpu_w(32, 18, 8);
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[14] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x112)) as i16 as i64 as u64;
                n.fpu_w(32, 16, 10);
                n.fpu_s(2, 6, 18, 4);
                n.r[25] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(0, 10, 16, 6);
                n.fpu_mtc1(18, n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.fpu_s(13, 8, 10, 0);
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 18);
                n.r[11] = n.fpu_mfc1(8);
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[11] as u32);
                cur_pc = 0x8027381C;
            }
            0x8027381C => {
                cyc += 10;
                n.r[11] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[11] as u32);
                n.fpu_s(2, 6, 16, 4);
                n.fpu_mtc1(16, 0u32);
                n.fpu_w(32, 8, 10);
                n.fpu_s(0, 18, 8, 6);
                n.fpu_s(60, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273874; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80273844; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273844(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273844 => {
                cyc += 12;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[8] as u32);
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[9] as u32);
                n.fpu_w(32, 8, 10);
                n.fpu_w(32, 16, 18);
                n.fpu_s(2, 6, 8, 4);
                let b_taken = 0u64 == 0u64;
                n.fpu_s(0, 22, 16, 6);
                if b_taken {
                    cur_pc = 0x8027387C;
                } else {
                    cur_pc = 0x80273874;
                }
            }
            0x80273874 => {
                cyc += 3;
                n.fpu_mtc1(22, 0u32);
                cur_pc = 0x8027387C;
            }
            0x8027387C => {
                cyc += 20;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x116)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[8] as u32);
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x120));
                n.fpu_w(32, 18, 4);
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[15] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_w(32, 8, 10);
                n.fpu_s(2, 6, 18, 16);
                n.fpu_s(0, 10, 8, 6);
                n.fpu_s(60, 0, 4, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802738D4;
                } else {
                    cur_pc = 0x802738CC;
                }
            }
            0x802738CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 20, 10, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802738DC; return;
                } else {
                    cur_pc = 0x802738D4;
                }
            }
            0x802738D4 => {
                cyc += 3;
                n.fpu_mtc1(20, 0u32);
                n.cycles = cyc; n.pc = 0x802738DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802738dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802738DC => {
                cyc += 11;
                n.r[13] = n.fpu_cfc1(31);
                n.r[9] = 0x1u64;
                n.fpu_ctc1(31, n.r[9] as u32);
                n.fpu_s(36, 18, 20, 0);
                n.r[9] = n.fpu_cfc1(31);
                n.r[1] = n.r[9] & 0x4u64;
                n.r[9] = n.r[9] & 0x78u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    cur_pc = 0x80273950;
                } else {
                    cur_pc = 0x80273908;
                }
            }
            0x80273908 => {
                cyc += 12;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[9] = 0x1u64;
                n.fpu_s(1, 18, 20, 18);
                n.fpu_ctc1(31, n.r[9] as u32);
                n.fpu_s(36, 18, 18, 0);
                n.r[9] = n.fpu_cfc1(31);
                n.r[1] = n.r[9] & 0x4u64;
                n.r[9] = n.r[9] & 0x78u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80273948;
                } else {
                    cur_pc = 0x80273938;
                }
            }
            0x80273938 => {
                cyc += 4;
                n.r[9] = n.fpu_mfc1(18);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[9] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273960; return;
                } else {
                    cur_pc = 0x80273948;
                }
            }
            0x80273948 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273960; return;
                } else {
                    cur_pc = 0x80273950;
                }
            }
            0x80273950 => {
                cyc += 4;
                n.r[9] = n.fpu_mfc1(18);
                let b_taken = (n.r[9] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80273948; return; }
                    cur_pc = 0x80273948;
                } else {
                    n.cycles = cyc; n.pc = 0x80273960; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273960(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273960 => {
                cyc += 13;
                n.fpu_ctc1(31, n.r[13] as u32);
                n.r[14] = 0x1u64;
                n.r[10] = n.r[9] & 0xFFFu64;
                n.r[11] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[14] as u32);
                n.fpu_s(36, 16, 22, 0);
                n.r[14] = n.fpu_cfc1(31);
                n.r[1] = n.r[14] & 0x4u64;
                n.r[14] = n.r[14] & 0x78u64;
                let b_taken = n.r[14] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    cur_pc = 0x802739DC;
                } else {
                    cur_pc = 0x80273994;
                }
            }
            0x80273994 => {
                cyc += 12;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[14] = 0x1u64;
                n.fpu_s(1, 16, 22, 16);
                n.fpu_ctc1(31, n.r[14] as u32);
                n.fpu_s(36, 16, 16, 0);
                n.r[14] = n.fpu_cfc1(31);
                n.r[1] = n.r[14] & 0x4u64;
                n.r[14] = n.r[14] & 0x78u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802739D4;
                } else {
                    cur_pc = 0x802739C4;
                }
            }
            0x802739C4 => {
                cyc += 4;
                n.r[14] = n.fpu_mfc1(16);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = n.r[14] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802739EC; return;
                } else {
                    cur_pc = 0x802739D4;
                }
            }
            0x802739D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802739EC; return;
                } else {
                    cur_pc = 0x802739DC;
                }
            }
            0x802739DC => {
                cyc += 4;
                n.r[14] = n.fpu_mfc1(16);
                let b_taken = (n.r[14] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802739D4; return; }
                    cur_pc = 0x802739D4;
                } else {
                    n.cycles = cyc; n.pc = 0x802739EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802739ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802739EC => {
                cyc += 11;
                n.r[15] = n.r[14] & 0xFFFu64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[12] = n.r[24] | n.r[1];
                n.r[25] = n.r[10] | n.r[12];
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[11] as u32);
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80273A20;
                } else {
                    cur_pc = 0x80273A18;
                }
            }
            0x80273A18 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[13];
                if b_taken {
                    cur_pc = 0x80273A24;
                } else {
                    cur_pc = 0x80273A20;
                }
            }
            0x80273A20 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80273A24;
            }
            0x80273A24 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80273A38;
                } else {
                    cur_pc = 0x80273A30;
                }
            }
            0x80273A30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273A3C; return;
                } else {
                    cur_pc = 0x80273A38;
                }
            }
            0x80273A38 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80273A3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273a3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273A3C => {
                cyc += 26;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[14] = n.r[17] & 0xFFFu64;
                n.r[15] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[11] = n.r[16] & 0xFFFu64;
                n.r[24] = n.r[11] | n.r[15];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB3000000u64;
                n.r[1] = 0x44800000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[25] as u32);
                n.w32(n.r[13] as u32, n.r[8] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x120));
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 8, 6);
                n.fpu_s(13, 10, 4, 0);
                n.r[14] = n.fpu_mfc1(10);
                n.multu(n.r[14] as u32, n.r[11] as u32);
                n.r[15] = n.lo;
                n.r[24] = ((n.r[15] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[1] = 0x44800000u64;
                if b_taken {
                    cur_pc = 0x80273AD0;
                } else {
                    cur_pc = 0x80273AA4;
                }
            }
            0x80273AA4 => {
                cyc += 11;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(3, 16, 18, 6);
                n.fpu_s(13, 8, 16, 0);
                n.r[12] = n.fpu_mfc1(8);
                n.multu(n.r[12] as u32, n.r[11] as u32);
                n.r[18] = n.lo;
                n.r[25] = ((n.r[18] as i32) >> 7) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[18] = n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273AD4; return;
                } else {
                    cur_pc = 0x80273AD0;
                }
            }
            0x80273AD0 => {
                cyc += 2;
                n.r[18] = 0u64;
                n.cycles = cyc; n.pc = 0x80273AD4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273ad4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273AD4 => {
                cyc += 7;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3DE0)) as u64;
                n.r[9] = n.r[13] & 0x1u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80273B08;
                } else {
                    cur_pc = 0x80273AF0;
                }
            }
            0x80273AF0 => {
                cyc += 6;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                n.r[17] = n.r[14];
                n.r[15] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[15];
                if b_taken {
                    cur_pc = 0x80273B0C;
                } else {
                    cur_pc = 0x80273B08;
                }
            }
            0x80273B08 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x80273B0C;
            }
            0x80273B0C => {
                cyc += 13;
                n.r[1] = 0x44800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x120));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.fpu_s(3, 18, 4, 10);
                n.fpu_s(13, 6, 18, 0);
                n.r[10] = n.fpu_mfc1(6);
                n.multu(n.r[10] as u32, n.r[12] as u32);
                n.r[11] = n.lo;
                n.r[25] = ((n.r[11] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[1] = 0x44800000u64;
                if b_taken {
                    cur_pc = 0x80273B6C;
                } else {
                    cur_pc = 0x80273B40;
                }
            }
            0x80273B40 => {
                cyc += 11;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(3, 8, 16, 10);
                n.fpu_s(13, 4, 8, 0);
                n.r[13] = n.fpu_mfc1(4);
                n.multu(n.r[13] as u32, n.r[12] as u32);
                n.r[16] = n.lo;
                n.r[9] = ((n.r[16] as i32) >> 7) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273B70; return;
                } else {
                    cur_pc = 0x80273B6C;
                }
            }
            0x80273B6C => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x80273B70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273b70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273B70 => {
                cyc += 32;
                n.r[24] = (0u32.wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[10] = n.r[24] & 0xFFFFu64;
                n.r[14] = ((n.r[17] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFFFu64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[15] | n.r[11];
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB2000000u64;
                n.r[1] = 0x44800000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[9] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x120));
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.fpu_s(3, 16, 18, 6);
                n.fpu_s(3, 4, 8, 6);
                n.fpu_s(13, 10, 16, 0);
                n.r[10] = n.fpu_mfc1(10);
                n.r[15] = n.r[10] & 0xFFFFu64;
                n.r[11] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.fpu_s(13, 18, 4, 0);
                n.r[8] = n.fpu_mfc1(18);
                n.r[13] = n.r[8] & 0xFFFFu64;
                cur_pc = 0x80273BEC;
            }
            0x80273BEC => {
                cyc += 2;
                n.r[12] = n.r[11] | n.r[13];
                cur_pc = 0x80273BF0;
            }
            0x80273BF0 => {
                cyc += 2;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u32);
                cur_pc = 0x80273BF4;
            }
            0x80273BF4 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x11F)) as u64;
                n.r[24] = n.r[14] & 0x6u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274244; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80273C04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273c04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273C04 => {
                cyc += 3;
                n.r[10] = n.r[14] & 0x1u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x80273C40;
                } else {
                    cur_pc = 0x80273C10;
                }
            }
            0x80273C10 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x120));
                n.fpu_mtc1(6, n.r[15] as u32);
                n.fpu_s(2, 8, 16, 10);
                n.fpu_w(32, 4, 6);
                n.fpu_s(0, 18, 4, 8);
                n.fpu_s(13, 16, 18, 0);
                n.r[8] = n.fpu_mfc1(16);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273C44; return;
                } else {
                    cur_pc = 0x80273C40;
                }
            }
            0x80273C40 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), 0u32);
                n.cycles = cyc; n.pc = 0x80273C44; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273c44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273C44 => {
                cyc += 29;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[15] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[13] as u32);
                n.w32(n.r[9] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFF000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[10] as u32);
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xFF)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = n.r[8] & 0xFFu64;
                n.r[13] = n.r[11] | n.r[1];
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x3DE0)) as u64;
                n.r[14] = n.r[24] & 0x2u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273CFC; return;
                } else {
                    cur_pc = 0x80273CB8;
                }
            }
            0x80273CB8 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xFF)) as u64;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273CFC; return;
                } else {
                    cur_pc = 0x80273CC8;
                }
            }
            0x80273CC8 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC9FD0000u64;
                n.r[1] = n.r[1] | 0xFE7u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r[8] & n.r[1];
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF9BFF0000u64;
                n.r[1] = n.r[1] | 0x80B0u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[9] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273D30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80273CF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273cf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273CF4 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x80273D30;
                } else {
                    cur_pc = 0x80273CFC;
                }
            }
            0x80273CFC => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB9000000u64;
                n.r[11] = n.r[11] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[25] as u32);
                n.w32(n.r[24] as u32, n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[14] = 0x500000u64;
                n.r[14] = n.r[14] | 0x4240u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273D60; return;
                } else {
                    cur_pc = 0x80273D30;
                }
            }
            0x80273D30 => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB9000000u64;
                n.r[12] = n.r[12] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[9] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[15] = 0xF0A0000u64;
                n.r[15] = n.r[15] | 0x7008u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80273D60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273d60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273D60 => {
                cyc += 19;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFC150000u64;
                n.r[14] = n.r[14] | 0x162Au64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFF2F0000u64;
                n.r[8] = n.r[8] | 0xFFFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x10F)) as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3DE0)) as u64;
                n.r[15] = n.r[13] & 0x4u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273DEC; return;
                } else {
                    cur_pc = 0x80273DAC;
                }
            }
            0x80273DAC => {
                cyc += 14;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x120));
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[5] = n.r[12];
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x112)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x116)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF80273DE4u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.cycles = cyc; n.pc = 0x802742D8; return;
            }
            0x80273DE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274244; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80273DEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273dec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273DEC => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x116)) as i16 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[24] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x120));
                n.fpu_w(32, 18, 8);
                n.r[12] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[12] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x112)) as i16 as i64 as u64;
                n.fpu_w(32, 4, 6);
                n.fpu_s(2, 10, 18, 16);
                n.r[25] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(0, 6, 4, 10);
                n.fpu_mtc1(18, n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.fpu_s(13, 8, 6, 0);
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_w(32, 4, 18);
                n.r[9] = n.fpu_mfc1(8);
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[9] as u32);
                cur_pc = 0x80273E6C;
            }
            0x80273E6C => {
                cyc += 10;
                n.r[9] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_s(2, 10, 4, 16);
                n.fpu_mtc1(4, 0u32);
                n.fpu_w(32, 8, 6);
                n.fpu_s(0, 18, 8, 10);
                n.fpu_s(60, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273EC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80273E94; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273e94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273E94 => {
                cyc += 12;
                n.r[13] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[11] as u32);
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[24] as u32);
                n.fpu_w(32, 8, 6);
                n.fpu_w(32, 4, 18);
                n.fpu_s(2, 10, 8, 16);
                let b_taken = 0u64 == 0u64;
                n.fpu_s(0, 22, 4, 10);
                if b_taken {
                    cur_pc = 0x80273ECC;
                } else {
                    cur_pc = 0x80273EC4;
                }
            }
            0x80273EC4 => {
                cyc += 3;
                n.fpu_mtc1(22, 0u32);
                cur_pc = 0x80273ECC;
            }
            0x80273ECC => {
                cyc += 20;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x116)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[11] as u32);
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x120));
                n.fpu_w(32, 18, 16);
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_w(32, 8, 6);
                n.fpu_s(2, 10, 18, 4);
                n.fpu_s(0, 6, 8, 10);
                n.fpu_s(60, 0, 16, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80273F24;
                } else {
                    cur_pc = 0x80273F1C;
                }
            }
            0x80273F1C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 20, 6, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273F2C; return;
                } else {
                    cur_pc = 0x80273F24;
                }
            }
            0x80273F24 => {
                cyc += 3;
                n.fpu_mtc1(20, 0u32);
                n.cycles = cyc; n.pc = 0x80273F2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273f2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273F2C => {
                cyc += 11;
                n.r[14] = n.fpu_cfc1(31);
                n.r[24] = 0x1u64;
                n.fpu_ctc1(31, n.r[24] as u32);
                n.fpu_s(36, 18, 20, 0);
                n.r[24] = n.fpu_cfc1(31);
                n.r[1] = n.r[24] & 0x4u64;
                n.r[24] = n.r[24] & 0x78u64;
                let b_taken = n.r[24] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    cur_pc = 0x80273FA0;
                } else {
                    cur_pc = 0x80273F58;
                }
            }
            0x80273F58 => {
                cyc += 12;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.fpu_s(1, 18, 20, 18);
                n.fpu_ctc1(31, n.r[24] as u32);
                n.fpu_s(36, 18, 18, 0);
                n.r[24] = n.fpu_cfc1(31);
                n.r[1] = n.r[24] & 0x4u64;
                n.r[24] = n.r[24] & 0x78u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80273F98;
                } else {
                    cur_pc = 0x80273F88;
                }
            }
            0x80273F88 => {
                cyc += 4;
                n.r[24] = n.fpu_mfc1(18);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = n.r[24] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273FB0; return;
                } else {
                    cur_pc = 0x80273F98;
                }
            }
            0x80273F98 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80273FB0; return;
                } else {
                    cur_pc = 0x80273FA0;
                }
            }
            0x80273FA0 => {
                cyc += 4;
                n.r[24] = n.fpu_mfc1(18);
                let b_taken = (n.r[24] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80273F98; return; }
                    cur_pc = 0x80273F98;
                } else {
                    n.cycles = cyc; n.pc = 0x80273FB0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80273fb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80273FB0 => {
                cyc += 13;
                n.fpu_ctc1(31, n.r[14] as u32);
                n.r[12] = 0x1u64;
                n.r[8] = n.r[24] & 0xFFFu64;
                n.r[9] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[12] as u32);
                n.fpu_s(36, 4, 22, 0);
                n.r[12] = n.fpu_cfc1(31);
                n.r[1] = n.r[12] & 0x4u64;
                n.r[12] = n.r[12] & 0x78u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027402C; return;
                } else {
                    cur_pc = 0x80273FE4;
                }
            }
            0x80273FE4 => {
                cyc += 12;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[12] = 0x1u64;
                n.fpu_s(1, 4, 22, 4);
                n.fpu_ctc1(31, n.r[12] as u32);
                n.fpu_s(36, 4, 4, 0);
                n.r[12] = n.fpu_cfc1(31);
                n.r[1] = n.r[12] & 0x4u64;
                n.r[12] = n.r[12] & 0x78u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80274024; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80274014; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

