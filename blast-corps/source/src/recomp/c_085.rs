// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80291040 {
            if v_pc < 0x80290788 {
                if v_pc < 0x802903C0 {
                    if v_pc < 0x802901B8 {
                        if v_pc >= 0x80290014 && v_pc <= 0x8029008C { f_80290014(n); }
                        else                         if v_pc >= 0x802900B8 && v_pc <= 0x802900B8 { f_802900b8(n); }
                        else                         if v_pc >= 0x80290138 && v_pc <= 0x80290138 { f_80290138(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802901B8 && v_pc <= 0x8029020C { f_802901b8(n); }
                        else                         if v_pc >= 0x80290240 && v_pc <= 0x80290240 { f_80290240(n); }
                        else                         if v_pc >= 0x802902C0 && v_pc <= 0x802902C0 { f_802902c0(n); }
                        else                         if v_pc >= 0x80290340 && v_pc <= 0x80290340 { f_80290340(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80290540 {
                        if v_pc >= 0x802903C0 && v_pc <= 0x802903C0 { f_802903c0(n); }
                        else                         if v_pc >= 0x80290440 && v_pc <= 0x80290440 { f_80290440(n); }
                        else                         if v_pc >= 0x802904C0 && v_pc <= 0x802904C0 { f_802904c0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80290540 && v_pc <= 0x80290540 { f_80290540(n); }
                        else                         if v_pc >= 0x802905C0 && v_pc <= 0x802905C0 { f_802905c0(n); }
                        else                         if v_pc >= 0x80290640 && v_pc <= 0x802906C8 { f_80290640(n); }
                        else                         if v_pc >= 0x802906E0 && v_pc <= 0x80290758 { f_802906e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80290B64 {
                    if v_pc < 0x80290920 {
                        if v_pc >= 0x80290788 && v_pc <= 0x80290788 { f_80290788(n); }
                        else                         if v_pc >= 0x802907FC && v_pc <= 0x802908A4 { f_802907fc(n); }
                        else                         if v_pc >= 0x802908B0 && v_pc <= 0x802908B0 { f_802908b0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80290920 && v_pc <= 0x8029097C { f_80290920(n); }
                        else                         if v_pc >= 0x802909BC && v_pc <= 0x802909BC { f_802909bc(n); }
                        else                         if v_pc >= 0x80290A3C && v_pc <= 0x80290A94 { f_80290a3c(n); }
                        else                         if v_pc >= 0x80290AC0 && v_pc <= 0x80290B54 { f_80290ac0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80290D98 {
                        if v_pc >= 0x80290B64 && v_pc <= 0x80290BA8 { f_80290b64(n); }
                        else                         if v_pc >= 0x80290BF4 && v_pc <= 0x80290C74 { f_80290bf4(n); }
                        else                         if v_pc >= 0x80290C80 && v_pc <= 0x80290CF8 { f_80290c80(n); }
                        else                         if v_pc >= 0x80290D14 && v_pc <= 0x80290D3C { f_80290d14(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80290D98 && v_pc <= 0x80290E3C { f_80290d98(n); }
                        else                         if v_pc >= 0x80290E44 && v_pc <= 0x80290ED8 { f_80290e44(n); }
                        else                         if v_pc >= 0x80290EE4 && v_pc <= 0x80290F70 { f_80290ee4(n); }
                        else                         if v_pc >= 0x80290F98 && v_pc <= 0x80291034 { f_80290f98(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802917E4 {
                if v_pc < 0x802913F4 {
                    if v_pc < 0x802911AC {
                        if v_pc >= 0x80291040 && v_pc <= 0x802910B4 { f_80291040(n); }
                        else                         if v_pc >= 0x802910C0 && v_pc <= 0x80291138 { f_802910c0(n); }
                        else                         if v_pc >= 0x80291140 && v_pc <= 0x802911A0 { f_80291140(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802911AC && v_pc <= 0x80291224 { f_802911ac(n); }
                        else                         if v_pc >= 0x8029122C && v_pc <= 0x80291288 { f_8029122c(n); }
                        else                         if v_pc >= 0x802912BC && v_pc <= 0x80291338 { f_802912bc(n); }
                        else                         if v_pc >= 0x8029134C && v_pc <= 0x802913CC { f_8029134c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802915BC {
                        if v_pc >= 0x802913F4 && v_pc <= 0x80291464 { f_802913f4(n); }
                        else                         if v_pc >= 0x80291474 && v_pc <= 0x80291510 { f_80291474(n); }
                        else                         if v_pc >= 0x80291518 && v_pc <= 0x80291594 { f_80291518(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802915BC && v_pc <= 0x8029165C { f_802915bc(n); }
                        else                         if v_pc >= 0x80291668 && v_pc <= 0x80291688 { f_80291668(n); }
                        else                         if v_pc >= 0x802916A8 && v_pc <= 0x8029172C { f_802916a8(n); }
                        else                         if v_pc >= 0x8029173C && v_pc <= 0x802917B0 { f_8029173c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80291BAC {
                    if v_pc < 0x80291998 {
                        if v_pc >= 0x802917E4 && v_pc <= 0x802917E4 { f_802917e4(n); }
                        else                         if v_pc >= 0x80291864 && v_pc <= 0x802918E4 { f_80291864(n); }
                        else                         if v_pc >= 0x80291904 && v_pc <= 0x80291918 { f_80291904(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80291998 && v_pc <= 0x80291998 { f_80291998(n); }
                        else                         if v_pc >= 0x80291A18 && v_pc <= 0x80291A18 { f_80291a18(n); }
                        else                         if v_pc >= 0x80291A98 && v_pc <= 0x80291AFC { f_80291a98(n); }
                        else                         if v_pc >= 0x80291B00 && v_pc <= 0x80291B60 { f_80291b00(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80291D9C {
                        if v_pc >= 0x80291BAC && v_pc <= 0x80291C10 { f_80291bac(n); }
                        else                         if v_pc >= 0x80291C18 && v_pc <= 0x80291C98 { f_80291c18(n); }
                        else                         if v_pc >= 0x80291C9C && v_pc <= 0x80291C9C { f_80291c9c(n); }
                        else                         if v_pc >= 0x80291D1C && v_pc <= 0x80291D1C { f_80291d1c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80291D9C && v_pc <= 0x80291E1C { f_80291d9c(n); }
                        else                         if v_pc >= 0x80291E48 && v_pc <= 0x80291EE0 { f_80291e48(n); }
                        else                         if v_pc >= 0x80291EF4 && v_pc <= 0x80291F7C { f_80291ef4(n); }
                        else                         if v_pc >= 0x80291F9C && v_pc <= 0x80291FF0 { f_80291f9c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80290014 || nxt > 0x80291FF0 { return; }
    }
}

pub fn f_80290014(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290014 => {
                cyc += 16;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A87), 0u64 as u8);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0u64;
                n.r[25] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80290054u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x2178)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CC8; return;
            }
            0x80290054 => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3A80), n.r[2] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028FE40; return;
                } else {
                    cur_pc = 0x8029008C;
                }
            }
            0x8029008C => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x3808), n.r[12] as u32);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x3808)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802906B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802900B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802900b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802900B8 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x38E8), n.r[14] as u32);
                n.r[12] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x38E4), n.r[11] as u32);
                n.r[24] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80290138; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290138(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290138 => {
                cyc += 33;
                n.w32((n.r[1] as u32).wrapping_sub(0x38E0), n.r[8] as u32);
                n.r[11] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x6)) as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC718)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x38D8), n.r[12] as u8);
                n.r[9] = n.r8((n.r[14] as u32).wrapping_add(0x10)) as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x2170)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[12] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802901B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802901b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802901B8 => {
                cyc += 21;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x4750)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x38D7), 0u64 as u8);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF803A0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x38D4), n.r[25] as u32);
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x38D8)) as u64;
                n.r[5] = n.r8((n.r[10] as u32).wrapping_add(0x7)) as u64;
                n.r[31] = 0xFFFFFFFF8029020Cu64;
                n.r[4] = ((n.r[10] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE9C8; return;
            }
            0x8029020C => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4750)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x38D0), n.r[12] as u32);
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029066C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80290240; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290240(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290240 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x38E8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3800), n.r[10] as u32);
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x38E4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802902C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802902c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802902C0 => {
                cyc += 33;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x38E4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x36C0)) as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x37FC), n.r[11] as u32);
                n.r[13] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x38E0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[15] as i32) >> 5) as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x37F8), n.r[8] as u32);
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80290340; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290340(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290340 => {
                cyc += 33;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37F2), n.r[11] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x38E4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x38E4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as i32) >> 5) as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[11] as i32) >> 5) as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x36C0)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37EC), n.r[13] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.cycles = cyc; n.pc = 0x802903C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802903c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802903C0 => {
                cyc += 33;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37E6), n.r[25] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x38E4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x38E8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as i32) >> 5) as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37E0), n.r[12] as u16);
                n.r[10] = ((n.r[25] as i32) >> 5) as i64 as u64;
                n.r[12] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80290440; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290440(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290440 => {
                cyc += 33;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x38E0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37F4), n.r[8] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as i32) >> 5) as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37F0), n.r[9] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x38E8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802904C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802904c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802904C0 => {
                cyc += 33;
                n.r[15] = ((n.r[13] as i32) >> 5) as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x38E0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37EE), n.r[12] as u16);
                n.r[14] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x38E8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37EA), n.r[8] as u16);
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as i32) >> 5) as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80290540; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290540(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290540 => {
                cyc += 33;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37E8), n.r[9] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x38E0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as i32) >> 5) as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x38E8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37E4), n.r[12] as u16);
                n.r[13] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.cycles = cyc; n.pc = 0x802905C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802905c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802905C0 => {
                cyc += 33;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x38E0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37E2), n.r[8] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[25] as i32) >> 5) as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x37DE), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80290640; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290640(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290640 => {
                cyc += 12;
                n.w8((n.r[1] as u32).wrapping_sub(0x37DA), 0u64 as u8);
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x37D9), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x36C0), n.r[10] as u8);
                cur_pc = 0x8029066C;
            }
            0x8029066C => {
                cyc += 17;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r8((n.r[14] as u32).wrapping_add(0x7)) as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x3808)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802900B8; return;
                } else {
                    cur_pc = 0x802906B0;
                }
            }
            0x802906B0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802906C0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                cur_pc = 0x802906C8;
            }
            0x802906C8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x74), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802916A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802906E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802906e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802906E0 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x11)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290FC0; return;
                } else {
                    cur_pc = 0x80290708;
                }
            }
            0x80290708 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290FC0; return;
                } else {
                    cur_pc = 0x80290714;
                }
            }
            0x80290714 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80290724;
                } else {
                    cur_pc = 0x80290720;
                }
            }
            0x80290720 => {
                cyc += 2;
                n.w16((n.r[8] as u32).wrapping_add(0xC), 0u64 as u16);
                cur_pc = 0x80290724;
            }
            0x80290724 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x3AA4)) as i16 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290A94; return;
                } else {
                    cur_pc = 0x80290748;
                }
            }
            0x80290748 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80290750u64;
                n.r[4] = n.r[12];
                n.cycles = cyc; n.pc = 0x802CE958; return;
            }
            0x80290750 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290A94; return;
                } else {
                    cur_pc = 0x80290758;
                }
            }
            0x80290758 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80290788u64;
                n.r[7] = n.r16((n.r[9] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE65C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290788(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290788 => {
                cyc += 29;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x6CE0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x6CDC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3AB0), n.r[10] as u32);
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3AA8), n.r[13] as u32);
                n.r[6] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802907FCu64;
                n.r[4] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE6F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802907fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802907FC => {
                cyc += 21;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x3808)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3AAC), n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x6CD4)) as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x42), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x70), 0u32);
                let b_taken = (n.r[12] as i64) <= 0;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A88), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290A94; return;
                } else {
                    cur_pc = 0x80290850;
                }
            }
            0x80290850 => {
                cyc += 18;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC718)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[13] as u32).wrapping_add(0x10)) as u64;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[11] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290A64; return;
                } else {
                    cur_pc = 0x80290898;
                }
            }
            0x80290898 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x28)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290A64; return;
                } else {
                    cur_pc = 0x802908A4;
                }
            }
            0x802908A4 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[9] as u32).wrapping_add(0x11)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290A64; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802908B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802908b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802908B0 => {
                cyc += 28;
                n.r[25] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.multu(n.r[8] as u32, n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[8] as u32);
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.r[25] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.multu(n.r[24] as u32, n.r[24] as u32);
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[11] as u32);
                n.r[15] = n.lo;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.multu(n.r[11] as u32, n.r[11] as u32);
                n.r[9] = n.lo;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF80290920u64;
                n.fpu_w(32, 12, 4);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290920(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290920 => {
                cyc += 23;
                n.fpu_s(13, 6, 0, 0);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[14] = n.fpu_mfc1(6);
                n.r[12] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[14] as u32);
                n.r[13] = n.r8((n.r[11] as u32).wrapping_add(0x10)) as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2172)) as i16 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290A64; return;
                } else {
                    cur_pc = 0x8029097C;
                }
            }
            0x8029097C => {
                cyc += 16;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF803A0000u64;
                n.r[7] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x38E8)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_sub(0x38E0)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802909BCu64;
                n.r[5] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802909bc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802909BC => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3A8C), n.r[2] as u32);
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[25] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A9E), n.r[14] as u8);
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80290A3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290a3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290A3C => {
                cyc += 11;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A9D), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.r[25] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x38D7), n.r[9] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x42), n.r[25] as u8);
                cur_pc = 0x80290A64;
            }
            0x80290A64 => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x3808)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80290A94;
                } else {
                    cur_pc = 0x80290A88;
                }
            }
            0x80290A88 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x42)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290850; return;
                } else {
                    cur_pc = 0x80290A94;
                }
            }
            0x80290A94 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80290AC0u64;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE4F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290ac0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290AC0 => {
                cyc += 16;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80290B00u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x2174)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CDF94; return;
            }
            0x80290B00 => {
                cyc += 4;
                n.w8((n.r[29] as u32).wrapping_add(0x6F), n.r[2] as u8);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x6F)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290D14; return;
                } else {
                    cur_pc = 0x80290B10;
                }
            }
            0x80290B10 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x6CD3)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x80290B3C;
                } else {
                    cur_pc = 0x80290B20;
                }
            }
            0x80290B20 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x6CD2)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80290B3C;
                } else {
                    cur_pc = 0x80290B30;
                }
            }
            0x80290B30 => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF4), n.r[8] as u8);
                cur_pc = 0x80290B3C;
            }
            0x80290B3C => {
                cyc += 6;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x443C)) as i16 as i64 as u64;
                n.r[9] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[9];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290B64; return;
                } else {
                    cur_pc = 0x80290B54;
                }
            }
            0x80290B54 => {
                cyc += 5;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.r[11] = n.r[16] ^ 0x9u64;
                n.r[11] = if n.r[11] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[11];
                n.cycles = cyc; n.pc = 0x80290B64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290b64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290B64 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x36B0)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[16] as u8);
                let b_taken = n.r[25] != n.r[10];
                if b_taken {
                    cur_pc = 0x80290B88;
                } else {
                    cur_pc = 0x80290B7C;
                }
            }
            0x80290B7C => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x80290B98;
                } else {
                    cur_pc = 0x80290B88;
                }
            }
            0x80290B88 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x6CD3)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290CF8; return;
                } else {
                    cur_pc = 0x80290B98;
                }
            }
            0x80290B98 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x6CD3)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290BF4; return;
                } else {
                    cur_pc = 0x80290BA8;
                }
            }
            0x80290BA8 => {
                cyc += 19;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x36B4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x36B8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x36BC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290C3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80290BF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290bf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290BF4 => {
                cyc += 19;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x36A4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x36A8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x36AC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[14] as u32);
                cur_pc = 0x80290C3C;
            }
            0x80290C3C => {
                cyc += 15;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.multu(n.r[24] as u32, n.r[24] as u32);
                n.r[15] = n.lo;
                n.multu(n.r[12] as u32, n.r[12] as u32);
                n.r[13] = n.lo;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.multu(n.r[9] as u32, n.r[9] as u32);
                n.r[11] = n.lo;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80290C74;
            }
            0x80290C74 => {
                cyc += 3;
                n.fpu_mtc1(8, n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF80290C80u64;
                n.fpu_w(32, 12, 8);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290c80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290C80 => {
                cyc += 28;
                n.r[1] = 0x41200000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.fpu_s(0, 16, 0, 10);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.r[12] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[13] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.fpu_mfc1(18);
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3AA4), n.r[14] as u16);
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x2420)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290D14; return;
                } else {
                    cur_pc = 0x80290CF0;
                }
            }
            0x80290CF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[8] as u32).wrapping_add(0xC), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290D14; return;
                } else {
                    cur_pc = 0x80290CF8;
                }
            }
            0x80290CF8 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3AA4), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x80290D14; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290d14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290D14 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[25] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290E10; return;
                } else {
                    cur_pc = 0x80290D3C;
                }
            }
            0x80290D3C => {
                cyc += 23;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x7412)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x7410)) as i16 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), 0u64 as u8);
                n.w16((n.r[29] as u32).wrapping_add(0x5C), n.r[24] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x5E), n.r[11] as u16);
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x10)) as u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[6] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[12] = 0xC8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[7] = n.r16((n.r[7] as u32).wrapping_sub(0x2174)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80290D98u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802CE5BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290d98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290D98 => {
                cyc += 17;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[5] = 0u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80290DDCu64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x2174)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CDB70; return;
            }
            0x80290DDC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x7410)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x5E)) as i16 as i64 as u64;
                let b_taken = n.r[11] != n.r[24];
                if b_taken {
                    cur_pc = 0x80290E04;
                } else {
                    cur_pc = 0x80290DF0;
                }
            }
            0x80290DF0 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x7412)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x5C)) as i16 as i64 as u64;
                let b_taken = n.r[25] == n.r[14];
                if b_taken {
                    cur_pc = 0x80290E14;
                } else {
                    cur_pc = 0x80290E04;
                }
            }
            0x80290E04 => {
                cyc += 3;
                n.r[12] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), n.r[12] as u8);
                if b_taken {
                    cur_pc = 0x80290E14;
                } else {
                    cur_pc = 0x80290E10;
                }
            }
            0x80290E10 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), 0u64 as u8);
                cur_pc = 0x80290E14;
            }
            0x80290E14 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x7410)) as i16 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x43), 0u64 as u8);
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x80290E3C;
                } else {
                    cur_pc = 0x80290E28;
                }
            }
            0x80290E28 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x7412)) as i16 as i64 as u64;
                n.r[1] = 0xFFFu64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290ECC; return;
                } else {
                    cur_pc = 0x80290E3C;
                }
            }
            0x80290E3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80290E44u64;
                n.cycles = cyc; n.pc = 0x8029B930; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290e44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290E44 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (300i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80290E5C;
                } else {
                    cur_pc = 0x80290E50;
                }
            }
            0x80290E50 => {
                cyc += 3;
                n.r[13] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x43), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x80290ECC;
                } else {
                    cur_pc = 0x80290E5C;
                }
            }
            0x80290E5C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80290EA8;
                } else {
                    cur_pc = 0x80290E68;
                }
            }
            0x80290E68 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80290E88u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x3AA2)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE3B8; return;
            }
            0x80290E88 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3AA2), n.r[2] as u16);
                if b_taken {
                    cur_pc = 0x80290ECC;
                } else {
                    cur_pc = 0x80290EA8;
                }
            }
            0x80290EA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80290EB0u64;
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x80290EB0 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3AA2), n.r[2] as u16);
                cur_pc = 0x80290ECC;
            }
            0x80290ECC => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290EE4; return;
                } else {
                    cur_pc = 0x80290ED8;
                }
            }
            0x80290ED8 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290F68; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80290EE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290ee4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290EE4 => {
                cyc += 10;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80290F68;
                } else {
                    cur_pc = 0x80290F0C;
                }
            }
            0x80290F0C => {
                cyc += 15;
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x10)) as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[5] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x2174)) as i16 as i64 as u64;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.r[31] = 0xFFFFFFFF80290F48u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x802CE880; return;
            }
            0x80290F48 => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3AA4), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x80290F70;
                } else {
                    cur_pc = 0x80290F68;
                }
            }
            0x80290F68 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80290F70u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE90C; return;
            }
            0x80290F70 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[13] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80290FA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80290F98; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80290f98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80290F98 => {
                cyc += 3;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[13] as u32).wrapping_add(0xC), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x80290FC0;
                } else {
                    cur_pc = 0x80290FA4;
                }
            }
            0x80290FA4 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3AA4), 0u64 as u16);
                cur_pc = 0x80290FC0;
            }
            0x80290FC0 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[10] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802915BC; return;
                } else {
                    cur_pc = 0x80290FE8;
                }
            }
            0x80290FE8 => {
                cyc += 19;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x13)) as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC718)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[12] as u32);
                n.r[8] = n.r8((n.r[10] as u32).wrapping_add(0x13)) as u64;
                n.r[15] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291040; return;
                } else {
                    cur_pc = 0x80291034;
                }
            }
            0x80291034 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[25] == n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029130C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80291040; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291040(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291040 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80291070u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            0x80291070 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802915BC; return;
                } else {
                    cur_pc = 0x80291080;
                }
            }
            0x80291080 => {
                cyc += 11;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3AB0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x802910B4;
                } else {
                    cur_pc = 0x802910AC;
                }
            }
            0x802910AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802910C0; return;
                } else {
                    cur_pc = 0x802910B4;
                }
            }
            0x802910B4 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802910C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802910c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802910C0 => {
                cyc += 18;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 10) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[9] as i32);
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x3AA4)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[13] as u32);
                n.multu(n.r[12] as u32, n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[12] as u32);
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x8029110C;
                } else {
                    cur_pc = 0x80291108;
                }
            }
            0x80291108 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80291108); return;
            }
            0x8029110C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80291124;
                } else {
                    cur_pc = 0x80291118;
                }
            }
            0x80291118 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x80291124;
                } else {
                    cur_pc = 0x80291120;
                }
            }
            0x80291120 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80291120); return;
            }
            0x80291124 => {
                cyc += 5;
                n.r[24] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                n.r[14] = ((n.r[24] as i32) >> 10) as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291140; return;
                } else {
                    cur_pc = 0x80291138;
                }
            }
            0x80291138 => {
                cyc += 3;
                n.r[15] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80291140; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291140(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291140 => {
                cyc += 22;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x3AA8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802911A0;
                } else {
                    cur_pc = 0x80291198;
                }
            }
            0x80291198 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802911AC; return;
                } else {
                    cur_pc = 0x802911A0;
                }
            }
            0x802911A0 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x802911AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802911ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802911AC => {
                cyc += 18;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 10) as i32 as i64 as u64;
                n.div(n.r[24] as i32, n.r[11] as i32);
                n.r[8] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.lo;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x3AA4)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                n.multu(n.r[14] as u32, n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x802911F8;
                } else {
                    cur_pc = 0x802911F4;
                }
            }
            0x802911F4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802911F4); return;
            }
            0x802911F8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[11] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80291210;
                } else {
                    cur_pc = 0x80291204;
                }
            }
            0x80291204 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80291210;
                } else {
                    cur_pc = 0x8029120C;
                }
            }
            0x8029120C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8029120C); return;
            }
            0x80291210 => {
                cyc += 5;
                n.r[9] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[9] as u32);
                n.r[10] = ((n.r[9] as i32) >> 10) as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029122C; return;
                } else {
                    cur_pc = 0x80291224;
                }
            }
            0x80291224 => {
                cyc += 3;
                n.r[25] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8029122C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029122c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029122C => {
                cyc += 23;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80291288u64;
                n.r[5] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            0x80291288 => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[2] as u32);
                n.r[14] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[9] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802912E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802912BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802912bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802912BC => {
                cyc += 11;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32(n.r[9] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3AA8), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802915BC; return;
                } else {
                    cur_pc = 0x802912E8;
                }
            }
            0x802912E8 => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3A8C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802915BC; return;
                } else {
                    cur_pc = 0x8029130C;
                }
            }
            0x8029130C => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[9] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029134C; return;
                } else {
                    cur_pc = 0x80291338;
                }
            }
            0x80291338 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x64u64;
                n.r[31] = 0xFFFFFFFF8029134Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029134c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029134C => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[13] as u32).wrapping_add(0x13)) as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x38DC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[9] = n.r32((n.r[13] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as u32) << 2) as i32 as i64 as u64;
                n.multu(n.r[9] as u32, n.r[25] as u32);
                n.r[10] = n.lo;
                n.multu(n.r[24] as u32, n.r[9] as u32);
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[14] = n.lo;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.r[11] = n.r32((n.r[13] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[8] as u32);
                cur_pc = 0x802913CC;
            }
            0x802913CC => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291594; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802913F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802913f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802913F4 => {
                cyc += 26;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[13] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = (0u32.wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.multu(n.r[25] as u32, n.r[10] as u32);
                n.r[14] = n.lo;
                n.multu(n.r[9] as u32, n.r[25] as u32);
                n.r[11] = n.lo;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[15] as u32);
                let b_taken = (n.r[12] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x80291464;
                } else {
                    cur_pc = 0x8029145C;
                }
            }
            0x8029145C => {
                cyc += 3;
                n.r[24] = (0u32.wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                cur_pc = 0x80291464;
            }
            0x80291464 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291518; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80291474; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291474(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291474 => {
                cyc += 31;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A9E), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = 0x1u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A9F), n.r[25] as u8);
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x3A9D)) as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC718)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802914F0u64;
                n.r[5] = n.r32((n.r[13] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CEA68; return;
            }
            0x802914F0 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80291510u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x3A9D)) as u64;
                n.cycles = cyc; n.pc = 0x80291724; return;
            }
            0x80291510 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802915BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80291518; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291518(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291518 => {
                cyc += 29;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as i32) >> 1) as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3A9C), n.r[11] as u32);
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3A98), 0u32);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xCu64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF8029158Cu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3A94), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8029158C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802915BC; return;
                } else {
                    cur_pc = 0x80291594;
                }
            }
            0x80291594 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x802915BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802915bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802915BC => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8029161C;
                } else {
                    cur_pc = 0x802915E4;
                }
            }
            0x802915E4 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[9] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8029161C;
                } else {
                    cur_pc = 0x802915F0;
                }
            }
            0x802915F0 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[9] as u32).wrapping_add(0x11)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x8029161C;
                } else {
                    cur_pc = 0x802915FC;
                }
            }
            0x802915FC => {
                cyc += 3;
                n.r[15] = n.r32((n.r[9] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029161C;
                } else {
                    cur_pc = 0x80291608;
                }
            }
            0x80291608 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8029161Cu64;
                n.r[6] = ((n.r[9] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8029161C => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[13] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291688; return;
                } else {
                    cur_pc = 0x80291644;
                }
            }
            0x80291644 => {
                cyc += 3;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291668; return;
                } else {
                    cur_pc = 0x80291650;
                }
            }
            0x80291650 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[13] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291668; return;
                } else {
                    cur_pc = 0x8029165C;
                }
            }
            0x8029165C => {
                cyc += 3;
                n.r[8] = n.r8((n.r[13] as u32).wrapping_add(0x11)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291688; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80291668; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291668(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291668 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80291688u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3A7C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x80291688 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.r[1] = if (n.r[11] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802906E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802916A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802916a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802916A8 => {
                cyc += 31;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36BC), n.r[10] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36B8), n.r[14] as u32);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36B4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x36B0), n.r[13] as u8);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36AC), n.r[8] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x36A8), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x36A4), n.r[9] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80291724 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x36C0)) as u64;
                cur_pc = 0x8029172C;
            }
            0x8029172C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), 0u64 as u8);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32(n.r[29] as u32, 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802917A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029173C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029173c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029173C => {
                cyc += 10;
                n.r[15] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC800)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x27)) as u64;
                let b_taken = n.r[9] != n.r[4];
                if b_taken {
                    cur_pc = 0x80291778;
                } else {
                    cur_pc = 0x80291764;
                }
            }
            0x80291764 => {
                cyc += 5;
                n.r[10] = 0x1u64;
                n.w8((n.r[8] as u32).wrapping_add(0x26), n.r[10] as u8);
                n.r[11] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x7), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x80291784;
                } else {
                    cur_pc = 0x80291778;
                }
            }
            0x80291778 => {
                cyc += 4;
                n.r[12] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[13] as u32);
                cur_pc = 0x80291784;
            }
            0x80291784 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802917A8;
                } else {
                    cur_pc = 0x80291790;
                }
            }
            0x80291790 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x36C0)) as u64;
                n.r[15] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029173C; return; }
                    cur_pc = 0x8029173C;
                } else {
                    cur_pc = 0x802917A8;
                }
            }
            0x802917A8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802917B0 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF78)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291904; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802917E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802917e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802917E4 => {
                cyc += 33;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.r[12] = n.r[12] | 0x1402u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB9000000u64;
                n.r[8] = n.r[8] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[9] = 0x550000u64;
                n.r[9] = n.r[9] | 0x2078u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFCFF0000u64;
                n.r[13] = n.r[13] | 0xFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFC0000u64;
                n.r[24] = n.r[24] | 0xF279u64;
                n.cycles = cyc; n.pc = 0x80291864; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291864(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291864 => {
                cyc += 33;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[15] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = 0x2205u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBB000000u64;
                n.r[11] = n.r[11] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[8] as u32);
                cur_pc = 0x802918E4;
            }
            0x802918E4 => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80291904; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291904(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291904 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), 0u32);
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291E90; return;
                } else {
                    cur_pc = 0x80291918;
                }
            }
            0x80291918 => {
                cyc += 32;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[12] as u32);
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(16, n.r[13] as u32);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.fpu_w(32, 18, 16);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xB00)) as i32 as i64 as u64;
                n.fpu_s(3, 10, 6, 8);
                n.fpu_mtc1(8, n.r[14] as u32);
                n.fpu_s(3, 6, 18, 4);
                n.r[5] = n.fpu_mfc1(10);
                n.fpu_w(32, 10, 8);
                n.fpu_s(3, 18, 10, 16);
                n.r[6] = n.fpu_mfc1(6);
                n.r[7] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF80291998u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291998(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291998 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[15] = 0x1040000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = 0x2000000u64;
                n.r[10] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0xB00)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFD100000u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x3A80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80291A18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291a18(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291A18 => {
                cyc += 33;
                n.r[25] = 0xFFFFFFFFF5100000u64;
                n.r[8] = 0x70C0000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x300u64;
                n.r[13] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDC08)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80291A98; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291a98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291A98 => {
                cyc += 20;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[14] as u32).wrapping_add(0x283)) as u64;
                n.r[25] = n.r8((n.r[14] as u32).wrapping_add(0x282)) as u64;
                n.multu(n.r[24] as u32, n.r[25] as u32);
                n.r[15] = n.lo;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80291AFC;
                } else {
                    cur_pc = 0x80291AE8;
                }
            }
            0x80291AE8 => {
                cyc += 5;
                n.multu(n.r[24] as u32, n.r[25] as u32);
                n.r[18] = n.lo;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291B00; return;
                } else {
                    cur_pc = 0x80291AFC;
                }
            }
            0x80291AFC => {
                cyc += 2;
                n.r[18] = 0x7FFu64;
                n.cycles = cyc; n.pc = 0x80291B00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291b00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291B00 => {
                cyc += 18;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x2176)) as u64;
                n.r[14] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[15] = ((n.r[14] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80291B50;
                } else {
                    cur_pc = 0x80291B48;
                }
            }
            0x80291B48 => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80291B50;
            }
            0x80291B50 => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80291B60;
                } else {
                    cur_pc = 0x80291B58;
                }
            }
            0x80291B58 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291BB8; return;
                } else {
                    cur_pc = 0x80291B60;
                }
            }
            0x80291B60 => {
                cyc += 19;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[17] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r8((n.r[17] as u32).wrapping_sub(0x2176)) as u64;
                n.r[10] = ((n.r[17] as u32) << 1) as i32 as i64 as u64;
                n.r[17] = n.r[10];
                let b_taken = (n.r[17] as i64) >= 0;
                n.r[12] = ((n.r[17] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291BB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80291BAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291bac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291BAC => {
                cyc += 3;
                n.r[1] = ((n.r[17] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80291BB4;
            }
            0x80291BB4 => {
                cyc += 2;
                n.r[17] = n.r[12];
                cur_pc = 0x80291BB8;
            }
            0x80291BB8 => {
                cyc += 18;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x2176)) as u64;
                n.r[24] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[25] = ((n.r[24] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80291C08;
                } else {
                    cur_pc = 0x80291C00;
                }
            }
            0x80291C00 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80291C08;
            }
            0x80291C08 => {
                cyc += 2;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291C18; return;
                } else {
                    cur_pc = 0x80291C10;
                }
            }
            0x80291C10 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291C70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80291C18; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291c18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291C18 => {
                cyc += 19;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[16] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x2176)) as u64;
                n.r[11] = ((n.r[16] as u32) << 1) as i32 as i64 as u64;
                n.r[16] = n.r[11];
                let b_taken = (n.r[16] as i64) >= 0;
                n.r[14] = ((n.r[16] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80291C6C;
                } else {
                    cur_pc = 0x80291C64;
                }
            }
            0x80291C64 => {
                cyc += 3;
                n.r[1] = ((n.r[16] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80291C6C;
            }
            0x80291C6C => {
                cyc += 2;
                n.r[16] = n.r[14];
                cur_pc = 0x80291C70;
            }
            0x80291C70 => {
                cyc += 4;
                n.r[15] = ((n.r[17] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[15] as i32, n.r[16] as i32);
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x80291C84;
                } else {
                    cur_pc = 0x80291C80;
                }
            }
            0x80291C80 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80291C80); return;
            }
            0x80291C84 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[16] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291C9C; return;
                } else {
                    cur_pc = 0x80291C90;
                }
            }
            0x80291C90 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291C9C; return;
                } else {
                    cur_pc = 0x80291C98;
                }
            }
            0x80291C98 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80291C98); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291c9c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291C9C => {
                cyc += 33;
                n.r[25] = n.r[18] & 0xFFFu64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[8] = n.lo;
                n.r[24] = n.r[8] & 0xFFFu64;
                n.r[10] = n.r[9] | n.r[1];
                n.r[12] = n.r[24] | n.r[10];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x3AA0)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[9] as u32);
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80291D1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291d1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291D1C => {
                cyc += 33;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x2176)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[24] as u32);
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as i32) >> 3) as i64 as u64;
                n.r[9] = n.r[25] & 0x1FFu64;
                n.r[24] = ((n.r[9] as u32) << 9) as i32 as i64 as u64;
                n.r[10] = n.r[24] | n.r[1];
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = 0xC0000u64;
                n.r[13] = n.r[13] | 0x300u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF2000000u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDC08)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80291D9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291d9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291D9C => {
                cyc += 33;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[11] as u32).wrapping_add(0x283)) as u64;
                n.r[9] = n.r8((n.r[11] as u32).wrapping_add(0x282)) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0xFFFu64;
                n.r[13] = ((n.r[12] as u32) << 12) as i32 as i64 as u64;
                n.r[25] = n.r[8] & 0xFFFu64;
                n.r[14] = n.r[25] | n.r[13];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[9] = 0x6000000u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDC08)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                cur_pc = 0x80291E1C;
            }
            0x80291E1C => {
                cyc += 11;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3AA0)) as u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80291E48u64;
                n.r[4] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291e48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291E48 => {
                cyc += 18;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBD000000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291918; return;
                } else {
                    cur_pc = 0x80291E90;
                }
            }
            0x80291E90 => {
                cyc += 18;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[15] as u32);
                n.w32(n.r[11] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80291ED8 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                cur_pc = 0x80291EE0;
            }
            0x80291EE0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80291F9C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80291EF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291ef4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291EF4 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x28)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    cur_pc = 0x80291F7C;
                } else {
                    cur_pc = 0x80291F20;
                }
            }
            0x80291F20 => {
                cyc += 23;
                n.w16((n.r[8] as u32).wrapping_add(0xC), 0u64 as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A87), n.r[11] as u8);
                n.r[6] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[7] = ((n.r[25] as u32).wrapping_add(0x2A)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80291F7Cu64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.cycles = cyc; n.pc = 0x802AACD4; return;
            }
            0x80291F7C => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[1] = if (n.r[8] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80291EF4; return; }
                    cur_pc = 0x80291EF4;
                } else {
                    n.cycles = cyc; n.pc = 0x80291F9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80291f9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80291F9C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80291FAC => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x38F0)) as i32 as i64 as u64;
                cur_pc = 0x80291FB4;
            }
            0x80291FB4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292074; return;
                } else {
                    cur_pc = 0x80291FC8;
                }
            }
            0x80291FC8 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFC550)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x29)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80292054; return;
                } else {
                    cur_pc = 0x80291FF0;
                }
            }
            0x80291FF0 => {
                cyc += 7;
                n.r[5] = n.r16((n.r[8] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[8] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[31] = 0xFFFFFFFF8029200Cu64;
                n.r[7] = n.r[8];
                n.cycles = cyc; n.pc = 0x802AAE1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

