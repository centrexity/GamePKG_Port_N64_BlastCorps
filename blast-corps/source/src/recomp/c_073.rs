// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80279088 {
            if v_pc < 0x802787F0 {
                if v_pc < 0x802783D8 {
                    if v_pc < 0x80278180 {
                        if v_pc >= 0x80278004 && v_pc <= 0x80278068 { f_80278004(n); }
                        else                         if v_pc >= 0x8027809C && v_pc <= 0x802780F8 { f_8027809c(n); }
                        else                         if v_pc >= 0x80278100 && v_pc <= 0x80278100 { f_80278100(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80278180 && v_pc <= 0x80278180 { f_80278180(n); }
                        else                         if v_pc >= 0x80278204 && v_pc <= 0x80278204 { f_80278204(n); }
                        else                         if v_pc >= 0x80278284 && v_pc <= 0x80278318 { f_80278284(n); }
                        else                         if v_pc >= 0x80278324 && v_pc <= 0x802783B4 { f_80278324(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802785F0 {
                        if v_pc >= 0x802783D8 && v_pc <= 0x80278450 { f_802783d8(n); }
                        else                         if v_pc >= 0x80278474 && v_pc <= 0x80278500 { f_80278474(n); }
                        else                         if v_pc >= 0x80278518 && v_pc <= 0x802785AC { f_80278518(n); }
                        else                         if v_pc >= 0x802785B4 && v_pc <= 0x802785E8 { f_802785b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802785F0 && v_pc <= 0x80278668 { f_802785f0(n); }
                        else                         if v_pc >= 0x80278670 && v_pc <= 0x802786E8 { f_80278670(n); }
                        else                         if v_pc >= 0x802786F0 && v_pc <= 0x80278768 { f_802786f0(n); }
                        else                         if v_pc >= 0x80278770 && v_pc <= 0x802787E8 { f_80278770(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80278BF0 {
                    if v_pc < 0x802789F0 {
                        if v_pc >= 0x802787F0 && v_pc <= 0x80278868 { f_802787f0(n); }
                        else                         if v_pc >= 0x80278870 && v_pc <= 0x802788E8 { f_80278870(n); }
                        else                         if v_pc >= 0x802788F0 && v_pc <= 0x80278968 { f_802788f0(n); }
                        else                         if v_pc >= 0x80278970 && v_pc <= 0x802789E8 { f_80278970(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802789F0 && v_pc <= 0x80278A68 { f_802789f0(n); }
                        else                         if v_pc >= 0x80278A70 && v_pc <= 0x80278AE8 { f_80278a70(n); }
                        else                         if v_pc >= 0x80278AF0 && v_pc <= 0x80278B68 { f_80278af0(n); }
                        else                         if v_pc >= 0x80278B70 && v_pc <= 0x80278BC4 { f_80278b70(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80278E54 {
                        if v_pc >= 0x80278BF0 && v_pc <= 0x80278C8C { f_80278bf0(n); }
                        else                         if v_pc >= 0x80278C9C && v_pc <= 0x80278D2C { f_80278c9c(n); }
                        else                         if v_pc >= 0x80278D38 && v_pc <= 0x80278D90 { f_80278d38(n); }
                        else                         if v_pc >= 0x80278DC4 && v_pc <= 0x80278E3C { f_80278dc4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80278E54 && v_pc <= 0x80278EDC { f_80278e54(n); }
                        else                         if v_pc >= 0x80278EF8 && v_pc <= 0x80278F40 { f_80278ef8(n); }
                        else                         if v_pc >= 0x80278F50 && v_pc <= 0x80278FEC { f_80278f50(n); }
                        else                         if v_pc >= 0x80278FF4 && v_pc <= 0x80279078 { f_80278ff4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8027981C {
                if v_pc < 0x802793F8 {
                    if v_pc < 0x8027922C {
                        if v_pc >= 0x80279088 && v_pc <= 0x802790F4 { f_80279088(n); }
                        else                         if v_pc >= 0x80279120 && v_pc <= 0x8027913C { f_80279120(n); }
                        else                         if v_pc >= 0x8027916C && v_pc <= 0x802791EC { f_8027916c(n); }
                        else                         if v_pc >= 0x802791FC && v_pc <= 0x802791FC { f_802791fc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027922C && v_pc <= 0x802792AC { f_8027922c(n); }
                        else                         if v_pc >= 0x802792C0 && v_pc <= 0x80279308 { f_802792c0(n); }
                        else                         if v_pc >= 0x80279338 && v_pc <= 0x802793B8 { f_80279338(n); }
                        else                         if v_pc >= 0x802793C8 && v_pc <= 0x802793C8 { f_802793c8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80279614 {
                        if v_pc >= 0x802793F8 && v_pc <= 0x80279494 { f_802793f8(n); }
                        else                         if v_pc >= 0x802794A4 && v_pc <= 0x802794F8 { f_802794a4(n); }
                        else                         if v_pc >= 0x80279514 && v_pc <= 0x80279514 { f_80279514(n); }
                        else                         if v_pc >= 0x80279594 && v_pc <= 0x80279594 { f_80279594(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80279614 && v_pc <= 0x8027969C { f_80279614(n); }
                        else                         if v_pc >= 0x802796B4 && v_pc <= 0x80279728 { f_802796b4(n); }
                        else                         if v_pc >= 0x80279730 && v_pc <= 0x80279778 { f_80279730(n); }
                        else                         if v_pc >= 0x8027979C && v_pc <= 0x8027979C { f_8027979c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80279C18 {
                    if v_pc < 0x80279A1C {
                        if v_pc >= 0x8027981C && v_pc <= 0x8027981C { f_8027981c(n); }
                        else                         if v_pc >= 0x8027989C && v_pc <= 0x8027989C { f_8027989c(n); }
                        else                         if v_pc >= 0x8027991C && v_pc <= 0x8027991C { f_8027991c(n); }
                        else                         if v_pc >= 0x8027999C && v_pc <= 0x8027999C { f_8027999c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80279A1C && v_pc <= 0x80279A1C { f_80279a1c(n); }
                        else                         if v_pc >= 0x80279A9C && v_pc <= 0x80279A9C { f_80279a9c(n); }
                        else                         if v_pc >= 0x80279B18 && v_pc <= 0x80279B18 { f_80279b18(n); }
                        else                         if v_pc >= 0x80279B98 && v_pc <= 0x80279B98 { f_80279b98(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80279DEC {
                        if v_pc >= 0x80279C18 && v_pc <= 0x80279C90 { f_80279c18(n); }
                        else                         if v_pc >= 0x80279CBC && v_pc <= 0x80279D18 { f_80279cbc(n); }
                        else                         if v_pc >= 0x80279D1C && v_pc <= 0x80279D64 { f_80279d1c(n); }
                        else                         if v_pc >= 0x80279D6C && v_pc <= 0x80279D6C { f_80279d6c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80279DEC && v_pc <= 0x80279DEC { f_80279dec(n); }
                        else                         if v_pc >= 0x80279E6C && v_pc <= 0x80279ED8 { f_80279e6c(n); }
                        else                         if v_pc >= 0x80279EE8 && v_pc <= 0x80279F78 { f_80279ee8(n); }
                        else                         if v_pc >= 0x80279F90 && v_pc <= 0x80279FA8 { f_80279f90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80278004 || nxt > 0x80279FA8 { return; }
    }
}

pub fn f_80278004(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278004 => {
                cyc += 13;
                n.r[8] = 0x15u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C4), n.r[8] as u8);
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFBDEC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x34C0), n.r[9] as u32);
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[25] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C5), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802780C8; return;
                } else {
                    cur_pc = 0x80278038;
                }
            }
            0x80278038 => {
                cyc += 12;
                n.r[11] = 0x15u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C4), n.r[11] as u8);
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFBE18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x34C0), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0x2u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C5), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802780C8; return;
                } else {
                    cur_pc = 0x80278068;
                }
            }
            0x80278068 => {
                cyc += 13;
                n.r[15] = 0x1Eu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C4), n.r[15] as u8);
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBE44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x34C0), n.r[24] as u32);
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[14] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C5), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802780C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027809C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027809c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027809C => {
                cyc += 12;
                n.r[8] = 0x22u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C4), n.r[8] as u8);
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFBE80)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x34C0), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), 0u64 as u8);
                n.w8((n.r[1] as u32).wrapping_sub(0x34C5), n.r[10] as u8);
                cur_pc = 0x802780C8;
            }
            0x802780C8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    cur_pc = 0x802780E4;
                } else {
                    cur_pc = 0x802780DC;
                }
            }
            0x802780DC => {
                cyc += 3;
                n.r[12] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[12] as u8);
                cur_pc = 0x802780E4;
            }
            0x802780E4 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278100; return;
                } else {
                    cur_pc = 0x802780F0;
                }
            }
            0x802780F0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278204; return;
                } else {
                    cur_pc = 0x802780F8;
                }
            }
            0x802780F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278304; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80278100; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278100(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278100 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[13] = 0x20u64;
                n.w16(n.r[14] as u32, n.r[13] as u16);
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[15] = 0x44u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[24] as u32).wrapping_add(0x2), n.r[15] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[25] = 0x4Eu64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x10), n.r[25] as u16);
                n.r[9] = 0x44u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[10] as u32).wrapping_add(0x12), n.r[9] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[11] = 0x4Eu64;
                n.w16((n.r[12] as u32).wrapping_add(0x20), n.r[11] as u16);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[13] = 0x17u64;
                n.w16((n.r[14] as u32).wrapping_add(0x22), n.r[13] as u16);
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[15] = 0x20u64;
                n.w16((n.r[24] as u32).wrapping_add(0x30), n.r[15] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[25] = 0x17u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.cycles = cyc; n.pc = 0x80278180; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278180(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278180 => {
                cyc += 33;
                n.w16((n.r[8] as u32).wrapping_add(0x32), n.r[25] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[9] = 0x1Au64;
                n.w16((n.r[10] as u32).wrapping_add(0x40), n.r[9] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[11] = 0x49u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[12] as u32).wrapping_add(0x42), n.r[11] as u16);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[13] = 0x54u64;
                n.w16((n.r[14] as u32).wrapping_add(0x50), n.r[13] as u16);
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[15] = 0x49u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[24] as u32).wrapping_add(0x52), n.r[15] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[25] = 0x54u64;
                n.w16((n.r[8] as u32).wrapping_add(0x60), n.r[25] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[9] = 0xDu64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[10] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[11] = 0x1Au64;
                n.w16((n.r[12] as u32).wrapping_add(0x70), n.r[11] as u16);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[13] = 0xDu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[14] as u32).wrapping_add(0x72), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278304; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80278204; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278204(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278204 => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[15] = 0xEEu64;
                n.w16(n.r[24] as u32, n.r[15] as u16);
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[25] = 0xDEu64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[8] as u32).wrapping_add(0x2), n.r[25] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[9] = 0x11Cu64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x10), n.r[9] as u16);
                n.r[11] = 0xDEu64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[12] as u32).wrapping_add(0x12), n.r[11] as u16);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[13] = 0x11Cu64;
                n.w16((n.r[14] as u32).wrapping_add(0x20), n.r[13] as u16);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[15] = 0xB1u64;
                n.w16((n.r[24] as u32).wrapping_add(0x22), n.r[15] as u16);
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[25] = 0xEEu64;
                n.w16((n.r[8] as u32).wrapping_add(0x30), n.r[25] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[9] = 0xB1u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.cycles = cyc; n.pc = 0x80278284; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278284(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278284 => {
                cyc += 33;
                n.w16((n.r[10] as u32).wrapping_add(0x32), n.r[9] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[11] = 0xE8u64;
                n.w16((n.r[12] as u32).wrapping_add(0x40), n.r[11] as u16);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[13] = 0xE3u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[14] as u32).wrapping_add(0x42), n.r[13] as u16);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[15] = 0x122u64;
                n.w16((n.r[24] as u32).wrapping_add(0x50), n.r[15] as u16);
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[25] = 0xE3u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[8] as u32).wrapping_add(0x52), n.r[25] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[9] = 0x122u64;
                n.w16((n.r[10] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[11] = 0xA7u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[12] as u32).wrapping_add(0x62), n.r[11] as u16);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[13] = 0xE8u64;
                n.w16((n.r[14] as u32).wrapping_add(0x70), n.r[13] as u16);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.r[15] = 0xA7u64;
                n.w16((n.r[24] as u32).wrapping_add(0x72), n.r[15] as u16);
                cur_pc = 0x80278304;
            }
            0x80278304 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80278318 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CC), 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278324(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278324 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x34CC)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278BC4; return;
                } else {
                    cur_pc = 0x80278354;
                }
            }
            0x80278354 => {
                cyc += 14;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x34C7)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x34C0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x34B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027838Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802A1040; return;
            }
            0x8027838C => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x34C8)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278494; return;
                } else {
                    cur_pc = 0x8027839C;
                }
            }
            0x8027839C => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278500; return;
                } else {
                    cur_pc = 0x802783A4;
                }
            }
            0x802783A4 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x34C9)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027842C; return;
                } else {
                    cur_pc = 0x802783B4;
                }
            }
            0x802783B4 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x34C6)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x34C5)) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r[15] & 0xFFu64;
                let b_taken = n.r[24] != n.r[8];
                n.w8((n.r[1] as u32).wrapping_sub(0x34C6), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278500; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802783D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802783d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802783D8 => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x34C7)) as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x34C4)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C6), 0u64 as u8);
                n.r[10] = n.r[9] & 0xFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[11] != n.r[12];
                n.w8((n.r[1] as u32).wrapping_sub(0x34C7), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278500; return;
                } else {
                    cur_pc = 0x80278408;
                }
            }
            0x80278408 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x34CA)) as u64;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C9), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CA), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278500; return;
                } else {
                    cur_pc = 0x8027842C;
                }
            }
            0x8027842C => {
                cyc += 9;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x34C6)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x34C5)) as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r[8] & 0xFFu64;
                let b_taken = n.r[25] != n.r[9];
                n.w8((n.r[1] as u32).wrapping_sub(0x34C6), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278500; return;
                } else {
                    cur_pc = 0x80278450;
                }
            }
            0x80278450 => {
                cyc += 9;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x34C7)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C6), 0u64 as u8);
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r[11] & 0xFFu64;
                let b_taken = n.r[12] != 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C7), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278500; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80278474; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278474(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278474 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x34CA)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C9), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CA), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x80278500;
                } else {
                    cur_pc = 0x80278494;
                }
            }
            0x80278494 => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x34C6)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x34C5)) as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r[24] & 0xFFu64;
                let b_taken = n.r[8] != n.r[25];
                n.w8((n.r[1] as u32).wrapping_sub(0x34C6), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x80278500;
                } else {
                    cur_pc = 0x802784B8;
                }
            }
            0x802784B8 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x34C7)) as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x34C4)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C6), 0u64 as u8);
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r[10] & 0xFFu64;
                let b_taken = n.r[11] != n.r[12];
                n.w8((n.r[1] as u32).wrapping_sub(0x34C7), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x80278500;
                } else {
                    cur_pc = 0x802784E4;
                }
            }
            0x802784E4 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x34CA)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34C7), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CA), n.r[14] as u8);
                cur_pc = 0x80278500;
            }
            0x80278500 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x34CB)) as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x34CA)) as u64;
                let b_taken = n.r[15] != n.r[24];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027851C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80278518; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278518(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278518 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x34CC), 0u64 as u8);
                cur_pc = 0x8027851C;
            }
            0x8027851C => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x34CA)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x8027856C;
                } else {
                    cur_pc = 0x8027852C;
                }
            }
            0x8027852C => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x34C7)) as u64;
                n.r[1] = if (n.r[25] as i64) < (5i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027856C;
                } else {
                    cur_pc = 0x80278540;
                }
            }
            0x80278540 => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8027855C;
                } else {
                    cur_pc = 0x80278548;
                }
            }
            0x80278548 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x69u64;
                n.r[31] = 0xFFFFFFFF8027855Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8027855C => {
                cyc += 4;
                n.r[9] = 0x50u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34AF), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802785F0; return;
                } else {
                    cur_pc = 0x8027856C;
                }
            }
            0x8027856C => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x34B0)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802785A0;
                } else {
                    cur_pc = 0x8027857C;
                }
            }
            0x8027857C => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x34AF)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFF1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34AF), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34B0), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802785F0; return;
                } else {
                    cur_pc = 0x802785A0;
                }
            }
            0x802785A0 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF802785ACu64;
                n.r[5] = 0x14u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x802785AC => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802785E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802785B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802785b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802785B4 => {
                cyc += 11;
                n.r[14] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34B0), n.r[14] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0x50u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34AF), n.r[15] as u8);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x69u64;
                n.r[31] = 0xFFFFFFFF802785E0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802785E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802785F0; return;
                } else {
                    cur_pc = 0x802785E8;
                }
            }
            0x802785E8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34AF), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802785F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802785f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802785F0 => {
                cyc += 31;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[25] = 0x1030000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[11] = 0x2000000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = 0x1020000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.r[8] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[11] as u32);
                cur_pc = 0x80278668;
            }
            0x80278668 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80278670; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278670(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278670 => {
                cyc += 31;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x1402u64;
                n.r[9] = 0x100000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB9000000u64;
                n.r[13] = n.r[13] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = 0xF0A0000u64;
                n.r[15] = n.r[15] | 0x4000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB6000000u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                cur_pc = 0x802786E8;
            }
            0x802786E8 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802786F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802786f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802786F0 => {
                cyc += 31;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[25] as u32);
                n.w32(n.r[11] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[8] = 0x204u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBB000000u64;
                n.r[12] = n.r[12] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFC750000u64;
                n.r[8] = n.r[8] | 0x7E44u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[11] as u32);
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFF83Cu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                cur_pc = 0x80278768;
            }
            0x80278768 => {
                cyc += 3;
                n.r[13] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80278770; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278770(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278770 => {
                cyc += 31;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFD100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x34AF)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r[15] & 0xFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF5100000u64;
                n.r[13] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802787E8;
            }
            0x802787E8 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x34B8)) as i32 as i64 as u64;
                n.r[12] = 0x70C0000u64;
                n.cycles = cyc; n.pc = 0x802787F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802787f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802787F0 => {
                cyc += 31;
                n.r[12] = n.r[12] | 0x300u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[25] as u32);
                n.w32(n.r[11] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = 0x7630000u64;
                n.r[10] = n.r[10] | 0xF0CDu64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                cur_pc = 0x80278868;
            }
            0x80278868 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF5100000u64;
                n.cycles = cyc; n.pc = 0x80278870; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278870(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278870 => {
                cyc += 31;
                n.r[12] = n.r[12] | 0x1400u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[13] = 0xC0000u64;
                n.r[13] = n.r[13] | 0x300u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[11] as u32);
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = 0x90000u64;
                n.r[9] = n.r[9] | 0xC09Cu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[13] = 0x4700000u64;
                n.r[13] = n.r[13] | 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[24] as u32);
                cur_pc = 0x802788E8;
            }
            0x802788E8 => {
                cyc += 3;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802788F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802788f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802788F0 => {
                cyc += 31;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFBD50)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0xA14u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = 0x141Eu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[15] as u32);
                cur_pc = 0x80278968;
            }
            0x80278968 => {
                cyc += 3;
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80278970; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278970(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278970 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFFBA000000u64;
                n.r[8] = n.r[8] | 0x1402u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB9000000u64;
                n.r[10] = n.r[10] | 0x31Du64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = 0x500000u64;
                n.r[14] = n.r[14] | 0x4240u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFC120000u64;
                n.r[25] = n.r[25] | 0x1824u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[12] as u32);
                cur_pc = 0x802789E8;
            }
            0x802789E8 => {
                cyc += 3;
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802789F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802789f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802789F0 => {
                cyc += 31;
                n.r[11] = 0xFFFFFFFFFF330000u64;
                n.r[11] = n.r[11] | 0xFFFFu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFD180000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFAD50)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[11] as u32);
                n.r[12] = 0xFFFFFFFFF5180000u64;
                n.w32(n.r[10] as u32, n.r[12] as u32);
                cur_pc = 0x80278A68;
            }
            0x80278A68 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = 0x70C0000u64;
                n.cycles = cyc; n.pc = 0x80278A70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278a70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278A70 => {
                cyc += 31;
                n.r[13] = n.r[13] | 0x300u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE6000000u64;
                n.r[10] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = 0x73F0000u64;
                n.r[14] = n.r[14] | 0xF080u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF5180000u64;
                n.r[13] = n.r[13] | 0x1000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = 0xC0000u64;
                n.r[15] = n.r[15] | 0x300u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                cur_pc = 0x80278AE8;
            }
            0x80278AE8 => {
                cyc += 3;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80278AF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278af0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278AF0 => {
                cyc += 31;
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = 0x70000u64;
                n.r[12] = n.r[12] | 0xC07Cu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[25] as u32);
                n.w32(n.r[11] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = 0x280000u64;
                n.r[8] = n.r[8] | 0x323Cu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x80278B68;
            }
            0x80278B68 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80278B70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278b70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278B70 => {
                cyc += 22;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = 0x280000u64;
                n.r[13] = n.r[13] | 0x3C46u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[11] as u32);
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80278BC4;
            }
            0x80278BC4 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278bf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278BF0 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 3) as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                let b_taken = n.r[9] == n.r[8];
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278E04; return;
                } else {
                    cur_pc = 0x80278C54;
                }
            }
            0x80278C54 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFB8u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) >> 24) as i32 as i64 as u64;
                n.r[16] = ((n.r[10] as u32) << 24) as i32 as i64 as u64;
                n.r[11] = ((n.r[16] as i32) >> 24) as i64 as u64;
                n.r[16] = n.r[11];
                let b_taken = n.r[16] == n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x3B), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x80278C8C;
                } else {
                    cur_pc = 0x80278C78;
                }
            }
            0x80278C78 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFB9u64;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278C9C; return;
                } else {
                    cur_pc = 0x80278C84;
                }
            }
            0x80278C84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278DC4; return;
                } else {
                    cur_pc = 0x80278C8C;
                }
            }
            0x80278C8C => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278DF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80278C9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278c9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278C9C => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) >> 8) as i32 as i64 as u64;
                n.r[8] = n.r[9] & 0xFFFFu64;
                let b_taken = n.r[8] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278D90; return;
                } else {
                    cur_pc = 0x80278CB8;
                }
            }
            0x80278CB8 => {
                cyc += 9;
                n.r[24] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x33), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                cur_pc = 0x80278CD8;
            }
            0x80278CD8 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x3FA0)) as i32 as i64 as u64;
                let b_taken = n.r[15] != n.r[9];
                if b_taken {
                    cur_pc = 0x80278D04;
                } else {
                    cur_pc = 0x80278CF8;
                }
            }
            0x80278CF8 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x80278D10;
                } else {
                    cur_pc = 0x80278D04;
                }
            }
            0x80278D04 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                cur_pc = 0x80278D10;
            }
            0x80278D10 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x80278D2C;
                } else {
                    cur_pc = 0x80278D1C;
                }
            }
            0x80278D1C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80278CD8; return; }
                    cur_pc = 0x80278CD8;
                } else {
                    cur_pc = 0x80278D2C;
                }
            }
            0x80278D2C => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278D58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80278D38; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278d38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278D38 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC644)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC63C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC610)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80278D58u64;
                n.r[7] = 0x9Du64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80278D58 => {
                cyc += 14;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x3F9C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278DF4; return;
                } else {
                    cur_pc = 0x80278D90;
                }
            }
            0x80278D90 => {
                cyc += 13;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[1] as u32);
                n.r[15] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278DF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80278DC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278dc4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278DC4 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[1] as u32);
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                cur_pc = 0x80278DF4;
            }
            0x80278DF4 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278C54; return;
                } else {
                    cur_pc = 0x80278E04;
                }
            }
            0x80278E04 => {
                cyc += 14;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80278E3C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80278E54u64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x80257490; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278e54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278E54 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0x8u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2E90), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x5460)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF80278E7Cu64;
                n.r[4] = n.r[15];
                n.cycles = cyc; n.pc = 0x80257490; return;
            }
            0x80278E7C => {
                cyc += 13;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2E88), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3398), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3394), 0u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2E80), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C00), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80278EB0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[5] as u32);
                n.r[1] = if (n.r[14] as i64) < (11i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[6] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), 0u32);
                if b_taken {
                    cur_pc = 0x80278EDC;
                } else {
                    cur_pc = 0x80278ED4;
                }
            }
            0x80278ED4 => {
                cyc += 3;
                n.r[15] = 0xAu64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[15] as u32);
                cur_pc = 0x80278EDC;
            }
            0x80278EDC => {
                cyc += 7;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xF4));
                n.fpu_s(60, 0, 6, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278F04; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80278EF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278ef8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278EF8 => {
                cyc += 4;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xF4));
                cur_pc = 0x80278F04;
            }
            0x80278F04 => {
                cyc += 15;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xF4));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2E84), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x2E7C));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2E80), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2E88), n.r[25] as u8);
                n.r[4] = 0x1u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80278F40u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802796D8; return;
            }
            0x80278F40 => {
                cyc += 4;
                n.w8((n.r[29] as u32).wrapping_add(0x43), n.r[2] as u8);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279078; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80278F50; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278f50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278F50 => {
                cyc += 28;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFCB60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[12] as u32).wrapping_add(0x4));
                n.fpu_lwc1(16, n.r[12] as u32);
                n.fpu_lwc1(8, (n.r[12] as u32).wrapping_add(0x8));
                n.fpu_s(13, 6, 4, 0);
                n.fpu_lwc1(4, (n.r[12] as u32).wrapping_add(0x10));
                n.fpu_s(13, 18, 16, 0);
                n.r[5] = n.fpu_mfc1(6);
                n.fpu_lwc1(16, (n.r[12] as u32).wrapping_add(0xC));
                n.fpu_s(13, 6, 4, 0);
                n.r[4] = n.fpu_mfc1(18);
                n.fpu_s(13, 10, 8, 0);
                n.r[8] = n.fpu_mfc1(6);
                n.fpu_s(13, 18, 16, 0);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.fpu_lwc1(8, (n.r[12] as u32).wrapping_add(0x14));
                n.r[6] = n.fpu_mfc1(10);
                n.r[7] = n.fpu_mfc1(18);
                n.fpu_s(13, 10, 8, 0);
                n.r[10] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF80278FC0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            0x80278FC0 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[11] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_w(33, 18, 16);
                n.fpu_d(60, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80278FF4; return;
                } else {
                    cur_pc = 0x80278FEC;
                }
            }
            0x80278FEC => {
                cyc += 3;
                n.r[13] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80278FF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80278ff4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80278FF4 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[15] as i32, n.r[24] as i32);
                n.r[4] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[15] as u32);
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80279018;
                } else {
                    cur_pc = 0x80279014;
                }
            }
            0x80279014 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80279014); return;
            }
            0x80279018 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80279030;
                } else {
                    cur_pc = 0x80279024;
                }
            }
            0x80279024 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x80279030;
                } else {
                    cur_pc = 0x8027902C;
                }
            }
            0x8027902C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027902C); return;
            }
            0x80279030 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80279038u64;
                n.cycles = cyc; n.pc = 0x802ACF3C; return;
            }
            0x80279038 => {
                cyc += 16;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[25] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_w(32, 8, 6);
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x3978));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(3, 18, 10, 16);
                n.fpu_d(2, 6, 18, 4);
                n.fpu_d(32, 8, 6, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x2E8C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279088; return;
                } else {
                    cur_pc = 0x80279078;
                }
            }
            0x80279078 => {
                cyc += 5;
                n.r[1] = 0x41C80000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x2E8C));
                n.cycles = cyc; n.pc = 0x80279088; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279088(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279088 => {
                cyc += 21;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x2E8C));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.r[1] = 0x40180000u64;
                n.fpu_d(3, 6, 18, 4);
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), 0u32);
                n.fpu_d(3, 16, 18, 10);
                n.fpu_d(32, 8, 6, 0);
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x3970));
                n.fpu_s(2, 18, 8, 6);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x44));
                n.fpu_d(32, 4, 16, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x48));
                cur_pc = 0x802790D8;
            }
            0x802790D8 => {
                cyc += 7;
                n.fpu_mtc1(10, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802790F4u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x802790F4 => {
                cyc += 11;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80279120u64;
                n.r[7] = 0xFFFFFFFFC2C80000u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279120(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279120 => {
                cyc += 7;
                n.fpu_mtc1(16, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[31] = 0xFFFFFFFF8027913Cu64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8027913C => {
                cyc += 12;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF8027916Cu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027916c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027916C => {
                cyc += 33;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_lwc1(4, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_s(13, 8, 4, 0);
                n.r[8] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = n.fpu_mfc1(8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4120), n.r[25] as u16);
                n.fpu_lwc1(6, (n.r[9] as u32).wrapping_add(0x4));
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 18, 6, 0);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x44));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = n.fpu_mfc1(18);
                n.fpu_s(7, 8, 4, 0);
                n.fpu_mtc1(6, 0u32);
                n.w16((n.r[1] as u32).wrapping_sub(0x411E), n.r[13] as u16);
                n.fpu_lwc1(10, (n.r[15] as u32).wrapping_add(0x8));
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 16, 10, 0);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(8);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = n.fpu_mfc1(16);
                n.r[6] = 0x0u64;
                cur_pc = 0x802791EC;
            }
            0x802791EC => {
                cyc += 4;
                n.r[7] = 0x3F800000u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = 0xFFFFFFFF802791FCu64;
                n.w16((n.r[1] as u32).wrapping_sub(0x411C), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802791fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802791FC => {
                cyc += 12;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF8027922Cu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027922c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027922C => {
                cyc += 33;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_lwc1(18, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_s(13, 10, 18, 0);
                n.r[12] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = n.fpu_mfc1(10);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x40F0), n.r[24] as u16);
                n.fpu_lwc1(16, (n.r[8] as u32).wrapping_add(0x4));
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 4, 16, 0);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.r[11] = n.fpu_mfc1(4);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.fpu_s(1, 16, 18, 10);
                n.w16((n.r[1] as u32).wrapping_sub(0x40EE), n.r[11] as u16);
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x8));
                n.fpu_mtc1(4, 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_s(13, 6, 8, 0);
                n.r[12] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(16);
                n.r[25] = n.fpu_mfc1(6);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                cur_pc = 0x802792AC;
            }
            0x802792AC => {
                cyc += 5;
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = 0xFFFFFFFF802792C0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x40EC), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802792c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802792C0 => {
                cyc += 11;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802792ECu64;
                n.r[7] = 0xFFFFFFFFC2C80000u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            0x802792EC => {
                cyc += 7;
                n.fpu_mtc1(8, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[31] = 0xFFFFFFFF80279308u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80279308 => {
                cyc += 12;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF80279338u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279338(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279338 => {
                cyc += 33;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_lwc1(6, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_s(13, 18, 6, 0);
                n.r[8] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = n.fpu_mfc1(18);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4110), n.r[12] as u16);
                n.fpu_lwc1(10, (n.r[10] as u32).wrapping_add(0x4));
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 16, 10, 0);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x44));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = n.fpu_mfc1(16);
                n.fpu_s(7, 18, 6, 0);
                n.fpu_mtc1(10, 0u32);
                n.w16((n.r[1] as u32).wrapping_sub(0x410E), n.r[14] as u16);
                n.fpu_lwc1(4, (n.r[24] as u32).wrapping_add(0x8));
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 8, 4, 0);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(18);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = n.fpu_mfc1(8);
                n.r[6] = 0x0u64;
                cur_pc = 0x802793B8;
            }
            0x802793B8 => {
                cyc += 4;
                n.r[7] = 0x3F800000u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = 0xFFFFFFFF802793C8u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x410C), n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802793c8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802793C8 => {
                cyc += 12;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF802793F8u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802793f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802793F8 => {
                cyc += 33;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_lwc1(16, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_s(13, 4, 16, 0);
                n.r[9] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = n.fpu_mfc1(4);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x4100), n.r[25] as u16);
                n.fpu_lwc1(8, (n.r[8] as u32).wrapping_add(0x4));
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 6, 8, 0);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x48));
                n.r[13] = n.fpu_mfc1(6);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x54));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x40FE), n.r[13] as u16);
                n.fpu_lwc1(18, (n.r[15] as u32).wrapping_add(0x8));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_s(13, 10, 18, 0);
                n.r[9] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_s(1, 8, 16, 4);
                n.r[12] = n.fpu_mfc1(10);
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x80279478;
            }
            0x80279478 => {
                cyc += 7;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x40FC), n.r[12] as u16);
                n.r[1] = if (n.r[13] as i64) < (6i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                let b_taken = n.r[1] != 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x54));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802790D8; return;
                } else {
                    cur_pc = 0x80279494;
                }
            }
            0x80279494 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802794a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802794A4 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7C00)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802794DC;
                } else {
                    cur_pc = 0x802794B4;
                }
            }
            0x802794B4 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x2E80)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x802794D0;
                } else {
                    cur_pc = 0x802794C8;
                }
            }
            0x802794C8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_sub(0x2E88), 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802794D0 => {
                cyc += 4;
                n.r[24] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2E88), n.r[24] as u8);
                cur_pc = 0x802794DC;
            }
            0x802794DC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802794E4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_sub(0x2E88), 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802794F0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x2E88)) as u64;
                cur_pc = 0x802794F8;
            }
            0x802794F8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = if n.r[4] < 0x1u64 { 1 } else { 0 };
                n.r[4] = n.r[14];
                n.r[4] = if n.r[4] < 0x1u64 { 1 } else { 0 };
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[4] & 0xFFu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279514(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279514 => {
                cyc += 33;
                n.fpu_mtc1(4, n.r[7] as u32);
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(10, 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x3398)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[24] as u32);
                n.fpu_s(33, 8, 6, 0);
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.fpu_d(3, 16, 8, 10);
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_w(32, 6, 4);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3398)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x3398)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[4] as u32);
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80279594; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279594(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279594 => {
                cyc += 33;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x3398)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x3398)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x3398)) as i32 as i64 as u64;
                n.fpu_d(32, 18, 16, 0);
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x34A0));
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_d(3, 16, 8, 10);
                n.fpu_mtc1(10, 0u32);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x3398)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_w(32, 6, 4);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_d(32, 18, 16, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x349C));
                n.r[1] = 0x40F00000u64;
                n.cycles = cyc; n.pc = 0x80279614; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279614(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279614 => {
                cyc += 33;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_d(3, 16, 8, 10);
                n.fpu_d(32, 18, 16, 0);
                n.fpu_mtc1(16, n.r[5] as u32);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x3498));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_w(32, 18, 16);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_s(3, 10, 6, 8);
                n.fpu_mtc1(8, n.r[6] as u32);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x3494));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_w(32, 10, 8);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_s(3, 6, 18, 4);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x3490));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_s(3, 18, 10, 16);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x348C));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3398), n.r[9] as u32);
                n.r[1] = 0xBu64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8027969C;
                } else {
                    cur_pc = 0x80279698;
                }
            }
            0x80279698 => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_sub(0x3398), 0u32);
                cur_pc = 0x8027969C;
            }
            0x8027969C => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x3394)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x3398)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802796D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802796B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802796b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802796B4 => {
                cyc += 6;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3394), n.r[12] as u32);
                n.r[1] = 0xBu64;
                let b_taken = n.r[12] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x802796D0;
                } else {
                    cur_pc = 0x802796CC;
                }
            }
            0x802796CC => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_sub(0x3394), 0u32);
                cur_pc = 0x802796D0;
            }
            0x802796D0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802796D8 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x3398)) as i32 as i64 as u64;
                cur_pc = 0x802796E0;
            }
            0x802796E0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[7] = n.r[4];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[7] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027973C; return;
                } else {
                    cur_pc = 0x802796F4;
                }
            }
            0x802796F4 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8027970C;
                } else {
                    cur_pc = 0x80279700;
                }
            }
            0x80279700 => {
                cyc += 3;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80279714;
                } else {
                    cur_pc = 0x8027970C;
                }
            }
            0x8027970C => {
                cyc += 3;
                n.r[25] = 0xAu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[25] as u32);
                cur_pc = 0x80279714;
            }
            0x80279714 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x3394)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279730; return;
                } else {
                    cur_pc = 0x80279728;
                }
            }
            0x80279728 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279770; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80279730; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279730(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279730 => {
                cyc += 3;
                n.r[7] = n.r[4];
                let b_taken = n.r[7] != 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802796F4; return;
                } else {
                    cur_pc = 0x8027973C;
                }
            }
            0x8027973C => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8027975C;
                } else {
                    cur_pc = 0x80279750;
                }
            }
            0x80279750 => {
                cyc += 3;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x80279764;
                } else {
                    cur_pc = 0x8027975C;
                }
            }
            0x8027975C => {
                cyc += 3;
                n.r[13] = 0xAu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[13] as u32);
                cur_pc = 0x80279764;
            }
            0x80279764 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.w32(n.r[6] as u32, n.r[14] as u32);
                cur_pc = 0x80279770;
            }
            0x80279770 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80279778 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF20)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x2E88)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[6] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[7] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279ED8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027979C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027979c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027979C => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD188)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = 0x3800000u64;
                n.r[25] = n.r[25] | 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[15] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBED0)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & n.r[1];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB6000000u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBC000000u64;
                n.r[9] = n.r[9] | 0x6u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBC000000u64;
                n.r[14] = n.r[14] | 0x1806u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8027981C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027981c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027981C => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBC000000u64;
                n.r[11] = n.r[11] | 0x1C06u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[7] = 0x3FAA0000u64;
                n.r[15] = n.r[25] & n.r[1];
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.r[7] = n.r[7] | 0xAAABu64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD2C8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027989C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027989c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027989C => {
                cyc += 33;
                n.r[14] = n.r[13] & n.r[1];
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFED000000u64;
                n.r[24] = 0x1E0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x168u64;
                n.r[9] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x602u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xDA)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = 0xC0u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBA000000u64;
                n.r[24] = n.r[24] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8027991C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027991c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027991C => {
                cyc += 33;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0x300000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFE000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFF100000u64;
                n.r[13] = n.r[13] | 0x77u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8027999C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027999c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027999C => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFC0000u64;
                n.r[11] = n.r[11] | 0xFFFCu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF61D0000u64;
                n.r[24] = n.r[24] | 0xC164u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80279A1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279a1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279A1C => {
                cyc += 33;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFF100000u64;
                n.r[24] = n.r[24] | 0x77u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x2E90)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = n.r[15] & n.r[1];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF61D0000u64;
                n.r[15] = n.r[15] | 0xC164u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80279A9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279a9c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279A9C => {
                cyc += 31;
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0x42C80000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x396C));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x2E8C)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF80279B18u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279b18(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279B18 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[15] = 0x1030000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD2C8)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & n.r[1];
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB4000000u64;
                n.r[1] = 0x42000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xDA)) as u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[8] as u32);
                n.fpu_mtc1(6, n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80279B98; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279b98(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279B98 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 10);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.fpu_s(3, 4, 16, 18);
                n.fpu_mtc1(18, n.r[10] as u32);
                n.fpu_w(32, 6, 18);
                n.fpu_s(3, 16, 8, 10);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xD0));
                n.fpu_s(3, 10, 6, 8);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xCC));
                n.fpu_mtc1(16, n.r[11] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_w(32, 18, 16);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xC8));
                n.fpu_d(3, 10, 6, 8);
                n.fpu_mtc1(18, n.r[12] as u32);
                n.fpu_w(32, 6, 18);
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(32, 16, 10, 0);
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                n.fpu_d(3, 18, 8, 10);
                n.cycles = cyc; n.pc = 0x80279C18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279c18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279C18 => {
                cyc += 23;
                n.fpu_mtc1(8, n.r[13] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_d(32, 6, 18, 0);
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_s(33, 18, 10, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC0));
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(3, 8, 18, 6);
                n.fpu_s(1, 18, 16, 4);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_d(32, 10, 8, 0);
                n.fpu_mtc1(11, 0u32);
                n.fpu_s(33, 8, 6, 0);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(60, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80279C90;
                } else {
                    cur_pc = 0x80279C74;
                }
            }
            0x80279C74 => {
                cyc += 8;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_mtc1(17, 0u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 18, 4, 0);
                n.fpu_d(1, 6, 16, 18);
                n.fpu_d(32, 8, 6, 0);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x98));
                cur_pc = 0x80279C90;
            }
            0x80279C90 => {
                cyc += 11;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xC8));
                n.fpu_mtc1(7, 0u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(1, 16, 10, 4);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x94));
                n.fpu_d(60, 0, 18, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279CD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80279CBC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279cbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279CBC => {
                cyc += 7;
                n.fpu_mtc1(9, 0u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(1, 10, 8, 18);
                n.fpu_d(32, 4, 10, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x94));
                cur_pc = 0x80279CD4;
            }
            0x80279CD4 => {
                cyc += 9;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x98));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 6, 16, 0);
                n.fpu_d(60, 0, 8, 6);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80279D18;
                } else {
                    cur_pc = 0x80279CF8;
                }
            }
            0x80279CF8 => {
                cyc += 9;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x94));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 10, 18, 0);
                n.fpu_d(60, 0, 4, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279D6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80279D1C; return;
                }
            }
            0x80279D18 => {
                cyc += 2;
                n.r[1] = 0x3F800000u64;
                n.cycles = cyc; n.pc = 0x80279D1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279d1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279D1C => {
                cyc += 18;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xD0));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xCC));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC8));
                n.fpu_mtc1(18, 0u32);
                n.fpu_mtc1(4, 0u32);
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD388)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF80279D64u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x802D62A8; return;
            }
            0x80279D64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279DEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80279D6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279d6c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279D6C => {
                cyc += 32;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 6, 16, 0);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_d(0, 18, 6, 8);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_s(33, 16, 4, 0);
                n.fpu_d(32, 10, 18, 0);
                n.r[1] = 0x3F800000u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xCC));
                n.fpu_d(0, 8, 16, 6);
                n.r[5] = n.fpu_mfc1(10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xD0));
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(32, 18, 8, 0);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC8));
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.fpu_mfc1(18);
                n.fpu_mtc1(18, 0u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD388)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x20));
                n.r[31] = 0xFFFFFFFF80279DECu64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x802D62A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279dec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279DEC => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[25] = 0x1020000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD388)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & n.r[1];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFB000000u64;
                n.r[10] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = 0x2u64;
                n.r[25] = n.r[24] & 0xFFu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB8000000u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80279E6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279e6c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279E6C => {
                cyc += 27;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r[12] & n.r[1];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFD188)) as i32 as i64 as u64;
                n.r[13] = 0x54Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = n.r[10];
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[5] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as i32) >> 3) as i64 as u64;
                n.r[31] = 0xFFFFFFFF80279ED8u64;
                n.r[5] = n.r[12];
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            0x80279ED8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279ee8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279EE8 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x150), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x158), n.r[6] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x2E88)) as u64;
                n.fpu_mtc1(4, 0u32);
                n.r[24] = 0x1u64;
                n.r[1] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x140), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[15] as u32);
                let b_taken = n.r[16] == n.r[1];
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xA8));
                if b_taken {
                    cur_pc = 0x80279F48;
                } else {
                    cur_pc = 0x80279F34;
                }
            }
            0x80279F34 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x80279F78;
                } else {
                    cur_pc = 0x80279F40;
                }
            }
            0x80279F40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279F98; return;
                } else {
                    cur_pc = 0x80279F48;
                }
            }
            0x80279F48 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x2E80)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x2E84)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[9];
                n.w32((n.r[1] as u32).wrapping_sub(0x2E80), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279F98; return;
                } else {
                    cur_pc = 0x80279F68;
                }
            }
            0x80279F68 => {
                cyc += 4;
                n.r[10] = 0x3u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2E88), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279F98; return;
                } else {
                    cur_pc = 0x80279F78;
                }
            }
            0x80279F78 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x2E80)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2E80), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80279F98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80279F90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80279f90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80279F90 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2E88), 0u64 as u8);
                cur_pc = 0x80279F98;
            }
            0x80279F98 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x2E88)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027A7C8; return;
                } else {
                    cur_pc = 0x80279FA8;
                }
            }
            0x80279FA8 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x602u64;
                n.r[13] = 0x80u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBA000000u64;
                n.r[25] = n.r[25] | 0x402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = 0x10u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x8027A028; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

