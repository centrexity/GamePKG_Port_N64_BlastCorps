// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80284F74 {
            if v_pc < 0x8028478C {
                if v_pc < 0x802843E8 {
                    if v_pc < 0x802841BC {
                        if v_pc >= 0x80284050 && v_pc <= 0x802840F0 { f_80284050(n); }
                        else                         if v_pc >= 0x802840F8 && v_pc <= 0x802840FC { f_802840f8(n); }
                        else                         if v_pc >= 0x8028413C && v_pc <= 0x8028413C { f_8028413c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802841BC && v_pc <= 0x802841BC { f_802841bc(n); }
                        else                         if v_pc >= 0x8028423C && v_pc <= 0x802842E8 { f_8028423c(n); }
                        else                         if v_pc >= 0x802842F0 && v_pc <= 0x80284308 { f_802842f0(n); }
                        else                         if v_pc >= 0x80284348 && v_pc <= 0x802843D0 { f_80284348(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802845CC {
                        if v_pc >= 0x802843E8 && v_pc <= 0x8028442C { f_802843e8(n); }
                        else                         if v_pc >= 0x80284484 && v_pc <= 0x8028451C { f_80284484(n); }
                        else                         if v_pc >= 0x80284530 && v_pc <= 0x80284598 { f_80284530(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802845CC && v_pc <= 0x802845FC { f_802845cc(n); }
                        else                         if v_pc >= 0x80284634 && v_pc <= 0x80284634 { f_80284634(n); }
                        else                         if v_pc >= 0x80284680 && v_pc <= 0x80284700 { f_80284680(n); }
                        else                         if v_pc >= 0x8028470C && v_pc <= 0x8028470C { f_8028470c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80284B90 {
                    if v_pc < 0x80284924 {
                        if v_pc >= 0x8028478C && v_pc <= 0x8028481C { f_8028478c(n); }
                        else                         if v_pc >= 0x80284824 && v_pc <= 0x8028489C { f_80284824(n); }
                        else                         if v_pc >= 0x802848A4 && v_pc <= 0x8028491C { f_802848a4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80284924 && v_pc <= 0x8028499C { f_80284924(n); }
                        else                         if v_pc >= 0x802849B4 && v_pc <= 0x80284A34 { f_802849b4(n); }
                        else                         if v_pc >= 0x80284A3C && v_pc <= 0x80284ABC { f_80284a3c(n); }
                        else                         if v_pc >= 0x80284ADC && v_pc <= 0x80284B7C { f_80284adc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80284D34 {
                        if v_pc >= 0x80284B90 && v_pc <= 0x80284C04 { f_80284b90(n); }
                        else                         if v_pc >= 0x80284C18 && v_pc <= 0x80284C90 { f_80284c18(n); }
                        else                         if v_pc >= 0x80284CA4 && v_pc <= 0x80284D20 { f_80284ca4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80284D34 && v_pc <= 0x80284D98 { f_80284d34(n); }
                        else                         if v_pc >= 0x80284DB0 && v_pc <= 0x80284E30 { f_80284db0(n); }
                        else                         if v_pc >= 0x80284E54 && v_pc <= 0x80284EEC { f_80284e54(n); }
                        else                         if v_pc >= 0x80284EF4 && v_pc <= 0x80284F6C { f_80284ef4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80285758 {
                if v_pc < 0x80285374 {
                    if v_pc < 0x80285130 {
                        if v_pc >= 0x80284F74 && v_pc <= 0x80284FEC { f_80284f74(n); }
                        else                         if v_pc >= 0x80284FF4 && v_pc <= 0x80285094 { f_80284ff4(n); }
                        else                         if v_pc >= 0x8028509C && v_pc <= 0x8028511C { f_8028509c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80285130 && v_pc <= 0x80285190 { f_80285130(n); }
                        else                         if v_pc >= 0x802851DC && v_pc <= 0x80285258 { f_802851dc(n); }
                        else                         if v_pc >= 0x80285260 && v_pc <= 0x802852EC { f_80285260(n); }
                        else                         if v_pc >= 0x802852F4 && v_pc <= 0x80285364 { f_802852f4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80285550 {
                        if v_pc >= 0x80285374 && v_pc <= 0x80285410 { f_80285374(n); }
                        else                         if v_pc >= 0x80285414 && v_pc <= 0x80285484 { f_80285414(n); }
                        else                         if v_pc >= 0x802854B0 && v_pc <= 0x80285548 { f_802854b0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80285550 && v_pc <= 0x802855D8 { f_80285550(n); }
                        else                         if v_pc >= 0x802855F4 && v_pc <= 0x80285674 { f_802855f4(n); }
                        else                         if v_pc >= 0x80285678 && v_pc <= 0x802856E4 { f_80285678(n); }
                        else                         if v_pc >= 0x802856E8 && v_pc <= 0x80285754 { f_802856e8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80285B9C {
                    if v_pc < 0x80285938 {
                        if v_pc >= 0x80285758 && v_pc <= 0x802857DC { f_80285758(n); }
                        else                         if v_pc >= 0x80285804 && v_pc <= 0x80285880 { f_80285804(n); }
                        else                         if v_pc >= 0x80285894 && v_pc <= 0x8028591C { f_80285894(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80285938 && v_pc <= 0x802859DC { f_80285938(n); }
                        else                         if v_pc >= 0x802859E4 && v_pc <= 0x80285A50 { f_802859e4(n); }
                        else                         if v_pc >= 0x80285A64 && v_pc <= 0x80285AB0 { f_80285a64(n); }
                        else                         if v_pc >= 0x80285B10 && v_pc <= 0x80285B94 { f_80285b10(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80285D7C {
                        if v_pc >= 0x80285B9C && v_pc <= 0x80285C3C { f_80285b9c(n); }
                        else                         if v_pc >= 0x80285C44 && v_pc <= 0x80285CC0 { f_80285c44(n); }
                        else                         if v_pc >= 0x80285CE0 && v_pc <= 0x80285D70 { f_80285ce0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80285D7C && v_pc <= 0x80285E04 { f_80285d7c(n); }
                        else                         if v_pc >= 0x80285E20 && v_pc <= 0x80285EB0 { f_80285e20(n); }
                        else                         if v_pc >= 0x80285EC0 && v_pc <= 0x80285F3C { f_80285ec0(n); }
                        else                         if v_pc >= 0x80285F68 && v_pc <= 0x80285FE8 { f_80285f68(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80284050 || nxt > 0x80285FE8 { return; }
    }
}

pub fn f_80284050(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284050 => {
                cyc += 33;
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[10] = 0x100000u64;
                n.r[11] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x31Du64;
                n.r[13] = 0xC180000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x4340u64;
                n.r[10] = 0xFFFFFFFFFC340000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x97FFu64;
                n.r[8] = 0x4FFE0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x7E38u64;
                n.r[13] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[11] as u32);
                cur_pc = 0x802840D0;
            }
            0x802840D0 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[13] as u32);
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (63i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802840F8; return;
                } else {
                    cur_pc = 0x802840F0;
                }
            }
            0x802840F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802840FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802840F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802840f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802840F8 => {
                cyc += 2;
                n.r[16] = 0x3Fu64;
                cur_pc = 0x802840FC;
            }
            0x802840FC => {
                cyc += 16;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[9] = n.r[16] & 0xFFu64;
                n.r[1] = 0xFFFFFFFFFFFFFF00u64;
                n.r[10] = n.r[9] | n.r[1];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[11] = 0x4300000u64;
                n.r[11] = n.r[11] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[25] as u32);
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD7B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028413Cu64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028413c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028413C => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.r[15] = 0xA14u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[14] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[24] = 0x141Eu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802841BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802841bc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802841BC => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFFBA000000u64;
                n.r[8] = n.r[8] | 0x1402u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFCFF0000u64;
                n.r[24] = n.r[24] | 0xFFFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFE0000u64;
                n.r[9] = n.r[9] | 0x773Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8028423C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028423c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028423C => {
                cyc += 15;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[8] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0xFFu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284484; return;
                } else {
                    cur_pc = 0x80284278;
                }
            }
            0x80284278 => {
                cyc += 20;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[25] = 0x500000u64;
                n.r[25] = n.r[25] | 0x41C8u64;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x28u64;
                n.divu(n.r[12] as u32, n.r[1] as u32);
                n.r[13] = n.hi;
                n.r[1] = if n.r[13] < 0x15u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802842D8;
                } else {
                    cur_pc = 0x802842C8;
                }
            }
            0x802842C8 => {
                cyc += 4;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x217)) as u64;
                n.r[1] = 0xAu64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802843A0; return;
                } else {
                    cur_pc = 0x802842D8;
                }
            }
            0x802842D8 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x20E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (34i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[14] as i64) < (83i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802843A0; return;
                } else {
                    cur_pc = 0x802842E8;
                }
            }
            0x802842E8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802843A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802842F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802842f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802842F0 => {
                cyc += 4;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x20C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (171i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[9] as i64) < (220i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802843A0; return;
                } else {
                    cur_pc = 0x80284300;
                }
            }
            0x80284300 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802843A0; return;
                } else {
                    cur_pc = 0x80284308;
                }
            }
            0x80284308 => {
                cyc += 16;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[8] = 0x4300000u64;
                n.r[8] = n.r[8] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFD830)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80284348u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284348(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284348 => {
                cyc += 23;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.r[8] = 0xA14u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[14] = 0x141Eu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[14] as u32);
                cur_pc = 0x802843A0;
            }
            0x802843A0 => {
                cyc += 4;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x20A)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (34i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[10] as i64) < (83i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284484; return;
                } else {
                    cur_pc = 0x802843B0;
                }
            }
            0x802843B0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284484; return;
                } else {
                    cur_pc = 0x802843B8;
                }
            }
            0x802843B8 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x208)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (176i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[15] as i64) < (215i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284484; return;
                } else {
                    cur_pc = 0x802843C8;
                }
            }
            0x802843C8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284484; return;
                } else {
                    cur_pc = 0x802843D0;
                }
            }
            0x802843D0 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7660)) as i32 as i64 as u64;
                n.r[1] = 0x980000u64;
                n.r[1] = n.r[1] | 0x967Fu64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284484; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802843E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802843e8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802843E8 => {
                cyc += 17;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[12] = 0x4300000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFD830)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028442Cu64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8028442C => {
                cyc += 23;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.r[13] = 0xA14u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[8] = 0x141Eu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80284484; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284484(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284484 => {
                cyc += 11;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x22C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x230)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[12] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[5] = n.r[12];
                n.r[4] = n.r[11];
                n.r[7] = n.r16((n.r[7] as u32).wrapping_add(0x7680)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802844B0u64;
                n.r[6] = n.r16((n.r[6] as u32).wrapping_add(0x767C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80284ADC; return;
            }
            0x802844B0 => {
                cyc += 27;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x37C8));
                n.fpu_s(33, 18, 10, 0);
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x138));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(1, 6, 18, 4);
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x37C0));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x138));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x37B8));
                n.fpu_s(33, 18, 10, 0);
                n.fpu_d(1, 16, 8, 6);
                n.r[1] = 0x3F800000u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x188)) as i32 as i64 as u64;
                n.fpu_d(0, 8, 18, 4);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.fpu_d(0, 6, 16, 8);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(7, 10, 6, 0);
                n.fpu_d(32, 18, 10, 0);
                n.r[5] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF8028451Cu64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8028451C => {
                cyc += 5;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[5] = 0x42680000u64;
                n.r[6] = 0x43430000u64;
                n.r[31] = 0xFFFFFFFF80284530u64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284530(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284530 => {
                cyc += 5;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x188)) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.r[6] = n.r[13];
                n.r[31] = 0xFFFFFFFF80284544u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x80284544 => {
                cyc += 7;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE5E0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[5] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80284560u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x188)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x80284560 => {
                cyc += 14;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[1] = 0xFFu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802845CC; return;
                } else {
                    cur_pc = 0x80284598;
                }
            }
            0x80284598 => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB9000000u64;
                n.r[14] = n.r[14] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = 0x550000u64;
                n.r[10] = n.r[10] | 0x2048u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802845FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802845CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802845cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802845CC => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB9000000u64;
                n.r[11] = n.r[11] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[13] = 0x500000u64;
                n.r[13] = n.r[13] | 0x41C8u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                cur_pc = 0x802845FC;
            }
            0x802845FC => {
                cyc += 14;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[10] = 0x1040000u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE5E0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80284634u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284634(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284634 => {
                cyc += 19;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = 0x4300000u64;
                n.r[14] = n.r[14] | 0x40u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFD830)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x22B)) as u64;
                n.r[15] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80284680u64;
                n.r[4] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284680(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284680 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.r[9] = 0xA14u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = 0x141Eu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[8] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[14] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80284700;
            }
            0x80284700 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284A98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028470C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028470c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028470C => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBB000000u64;
                n.r[12] = n.r[12] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBA000000u64;
                n.r[13] = n.r[13] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[25] = 0x500000u64;
                n.r[25] = n.r[25] | 0x4340u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x8028478C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028478c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028478C => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFCFF0000u64;
                n.r[24] = n.r[24] | 0x97FFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFF2E0000u64;
                n.r[9] = n.r[9] | 0x7F3Fu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[8] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (128i64) { 1 } else { 0 };
                cur_pc = 0x8028480C;
            }
            0x8028480C => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028481C;
                } else {
                    cur_pc = 0x80284814;
                }
            }
            0x80284814 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x7Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284824; return;
                } else {
                    cur_pc = 0x8028481C;
                }
            }
            0x8028481C => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80284824; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284824(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284824 => {
                cyc += 31;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = n.r[16] & 0xFFu64;
                n.r[10] = 0xFFFFFFFFFD700000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD6B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF5700000u64;
                n.r[9] = 0x7080000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x200u64;
                n.r[25] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF3000000u64;
                cur_pc = 0x8028489C;
            }
            0x8028489C => {
                cyc += 3;
                n.r[10] = 0x7070000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802848A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802848a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802848A4 => {
                cyc += 31;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[8] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0xF800u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF5680000u64;
                n.r[9] = n.r[9] | 0x200u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[15] = 0x80000u64;
                n.r[15] = n.r[15] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF2000000u64;
                cur_pc = 0x8028491C;
            }
            0x8028491C => {
                cyc += 3;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x80284924; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284924(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284924 => {
                cyc += 25;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[14] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = 0x10000u64;
                n.r[24] = n.r[24] | 0xC07Cu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x224)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x2650)) as i32 as i64 as u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = 0xFFFFFFFF80284988u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            0x80284988 => {
                cyc += 5;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1C8)) as i32 as i64 as u64;
                n.r[5] = 0x42680000u64;
                n.r[6] = 0x43430000u64;
                n.r[31] = 0xFFFFFFFF8028499Cu64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            0x8028499C => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x224)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x5C0)) as i32 as i64 as u64;
                n.r[4] = n.r[10];
                n.r[31] = 0xFFFFFFFF802849B4u64;
                n.r[6] = n.r[10];
                n.cycles = cyc; n.pc = 0x802DB040; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802849b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802849B4 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x2650));
                n.r[1] = 0x40100000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 6, 8, 0);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.fpu_d(0, 18, 6, 10);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.fpu_d(32, 4, 18, 0);
                n.r[25] = 0x1020000u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[8] as u32);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x2650));
                n.r[25] = n.r[25] | 0x40u64;
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = 0x2000000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x5C0)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[10] = 0x4300000u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[9] as u32);
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD7F0)) as i32 as i64 as u64;
                cur_pc = 0x80284A34;
            }
            0x80284A34 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80284A3Cu64;
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284a3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284A3C => {
                cyc += 24;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.r[24] = 0xA14u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xA0000u64;
                n.r[25] = n.r[25] | 0x141Eu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                cur_pc = 0x80284A98;
            }
            0x80284A98 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x21C), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80284ABC;
            }
            0x80284ABC => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x220)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x21C)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x220)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284adc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284ADC => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.multu(n.r[24] as u32, n.r[24] as u32);
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.multu(n.r[10] as u32, n.r[10] as u32);
                n.r[11] = n.lo;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF80284B34u64;
                n.fpu_w(32, 12, 4);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x80284B34 => {
                cyc += 10;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(60, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80284B68;
                } else {
                    cur_pc = 0x80284B5C;
                }
            }
            0x80284B5C => {
                cyc += 3;
                n.fpu_mtc1(0, 0u32);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284D98; return;
                } else {
                    cur_pc = 0x80284B68;
                }
            }
            0x80284B68 => {
                cyc += 5;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284BF0; return;
                } else {
                    cur_pc = 0x80284B7C;
                }
            }
            0x80284B7C => {
                cyc += 5;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284BF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80284B90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284b90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284B90 => {
                cyc += 13;
                n.r[8] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x37B0));
                n.fpu_w(33, 18, 16);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(2, 6, 18, 4);
                n.fpu_d(3, 16, 6, 10);
                n.fpu_d(13, 18, 16, 0);
                n.r[4] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF80284BC4u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80284BC4 => {
                cyc += 11;
                n.fpu_mtc1(4, n.r[2] as u32);
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_w(33, 8, 4);
                n.fpu_mtc1(6, 0u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x37A8));
                n.fpu_d(3, 10, 8, 6);
                n.fpu_d(2, 18, 10, 16);
                let b_taken = 0u64 == 0u64;
                n.fpu_d(32, 0, 18, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284D98; return;
                } else {
                    cur_pc = 0x80284BF0;
                }
            }
            0x80284BF0 => {
                cyc += 5;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284C7C; return;
                } else {
                    cur_pc = 0x80284C04;
                }
            }
            0x80284C04 => {
                cyc += 5;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284C7C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80284C18; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284c18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284C18 => {
                cyc += 13;
                n.r[15] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x37A0));
                n.fpu_w(33, 8, 4);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(2, 10, 8, 6);
                n.fpu_d(3, 4, 10, 18);
                n.fpu_d(13, 8, 4, 0);
                n.r[4] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF80284C4Cu64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80284C4C => {
                cyc += 12;
                n.r[13] = ((n.r[2] as u32).wrapping_add(0x4000)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_w(33, 16, 6);
                n.fpu_mtc1(10, 0u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x3798));
                n.fpu_d(3, 18, 16, 10);
                n.fpu_d(2, 8, 18, 4);
                let b_taken = 0u64 == 0u64;
                n.fpu_d(32, 0, 8, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284D98; return;
                } else {
                    cur_pc = 0x80284C7C;
                }
            }
            0x80284C7C => {
                cyc += 5;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284D0C; return;
                } else {
                    cur_pc = 0x80284C90;
                }
            }
            0x80284C90 => {
                cyc += 5;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284D0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80284CA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284ca4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284CA4 => {
                cyc += 13;
                n.r[25] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3790));
                n.fpu_w(33, 16, 6);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_s(33, 8, 4, 0);
                n.fpu_d(2, 18, 16, 10);
                n.fpu_d(3, 6, 18, 8);
                n.fpu_d(13, 16, 6, 0);
                n.r[4] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF80284CD8u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80284CD8 => {
                cyc += 13;
                n.r[1] = 0x8000u64;
                n.r[11] = ((n.r[2] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[11] as u32);
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_w(33, 4, 10);
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x3788));
                n.fpu_d(3, 8, 4, 18);
                n.fpu_d(2, 16, 8, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_d(32, 0, 16, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284D98; return;
                } else {
                    cur_pc = 0x80284D0C;
                }
            }
            0x80284D0C => {
                cyc += 5;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284D98; return;
                } else {
                    cur_pc = 0x80284D20;
                }
            }
            0x80284D20 => {
                cyc += 5;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284D98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80284D34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284d34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284D34 => {
                cyc += 13;
                n.r[10] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3780));
                n.fpu_w(33, 4, 10);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_s(33, 16, 6, 0);
                n.fpu_d(2, 8, 4, 18);
                n.fpu_d(3, 10, 8, 16);
                n.fpu_d(13, 4, 10, 0);
                n.r[4] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80284D68u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80284D68 => {
                cyc += 13;
                n.r[1] = 0xC000u64;
                n.r[14] = ((n.r[2] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[14] as u32);
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_w(33, 6, 18);
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3778));
                n.fpu_d(3, 16, 6, 8);
                n.fpu_d(2, 4, 16, 10);
                n.fpu_d(32, 0, 4, 0);
                cur_pc = 0x80284D98;
            }
            0x80284D98 => {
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

pub fn f_80284db0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284DB0 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFF80200000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE660)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7090)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFE678)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x690)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802E0000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE660)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x53F0)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE678)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802E0000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFE660)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x53F0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x8), n.r[12] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE678)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802E0000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x8), n.r[14] as u32);
                cur_pc = 0x80284E30;
            }
            0x80284E30 => {
                cyc += 9;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFE660)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x53F0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), n.r[24] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE678)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[9] as u32).wrapping_add(0xC), n.r[8] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284e54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284E54 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE698)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0x1u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                n.w8((n.r[1] as u32).wrapping_sub(0x1974), n.r[13] as u8);
                n.r[14] = 0x1u64;
                n.w32((n.r[15] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[1] = 0x4u64;
                cur_pc = 0x80284ED4;
            }
            0x80284ED4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80284EEC;
                } else {
                    cur_pc = 0x80284EDC;
                }
            }
            0x80284EDC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x14), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80284EF4; return;
                } else {
                    cur_pc = 0x80284EEC;
                }
            }
            0x80284EEC => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x14), 0u32);
                n.cycles = cyc; n.pc = 0x80284EF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284ef4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284EF4 => {
                cyc += 31;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802E0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x6820)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802E0000u64;
                n.r[24] = 0xFFFFFFFF802E0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x6820)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x68F0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x19A0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0x1000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0x800u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x1988)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7750)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                cur_pc = 0x80284F6C;
            }
            0x80284F6C => {
                cyc += 3;
                n.r[11] = 0x400u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x80284F74; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284f74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284F74 => {
                cyc += 31;
                n.w32((n.r[15] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0xA000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x196C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFAFB0)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x196C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0x900u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x53D8)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x48), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                cur_pc = 0x80284FEC;
            }
            0x80284FEC => {
                cyc += 3;
                n.w32((n.r[14] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80284FF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80284ff4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80284FF4 => {
                cyc += 15;
                n.r[24] = 0x3u64;
                n.w32(n.r[15] as u32, 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x54), n.r[8] as u32);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = n.r[10] | n.r[11];
                n.w32((n.r[13] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80285040;
                } else {
                    cur_pc = 0x80285030;
                }
            }
            0x80285030 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r[25] | 0x40u64;
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[9] as u32);
                cur_pc = 0x80285040;
            }
            0x80285040 => {
                cyc += 21;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0xC), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x56D8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802850A4; return;
                } else {
                    cur_pc = 0x80285094;
                }
            }
            0x80285094 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028509Cu64;
                n.cycles = cyc; n.pc = 0x802D6710; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028509c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028509C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802850EC;
                } else {
                    cur_pc = 0x802850A4;
                }
            }
            0x802850A4 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802850B0u64;
                n.r[5] = 0x60u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x802850B0 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802850BCu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x802850BC => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[9] as u32, n.r[1] as u32);
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = (n.r[1] as u32) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.r[4] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802850ECu64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x802850EC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5440)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80285100u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80285100 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80285110 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                cur_pc = 0x8028511C;
            }
            0x8028511C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x53D8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80285130u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285130(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285130 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32) >> 16) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0xFFFFu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1974), 0u64 as u8);
                let b_taken = n.r[25] == n.r[8];
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x8028516C;
                } else {
                    cur_pc = 0x80285158;
                }
            }
            0x80285158 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC890)) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[31] = 0xFFFFFFFF8028516Cu64;
                n.r[6] = n.r[25];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8028516C => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028511C; return;
                } else {
                    cur_pc = 0x8028517C;
                }
            }
            0x8028517C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80285190 => {
                cyc += 20;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4B82)) as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x706C)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1585), n.r[8] as u8);
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802851E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802851E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802851dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802851DC => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                cur_pc = 0x802851E0;
            }
            0x802851E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802851F0;
                } else {
                    cur_pc = 0x802851E8;
                }
            }
            0x802851E8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x1585)) as u64;
                cur_pc = 0x802851F0;
            }
            0x802851F0 => {
                cyc += 23;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x4EF0)) as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4B08)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x158C), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[13] = n.r[10] & 0x7u64;
                if b_taken {
                    cur_pc = 0x80285258;
                } else {
                    cur_pc = 0x8028524C;
                }
            }
            0x8028524C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80285258;
                } else {
                    cur_pc = 0x80285254;
                }
            }
            0x80285254 => {
                cyc += 2;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                cur_pc = 0x80285258;
            }
            0x80285258 => {
                cyc += 3;
                n.w8((n.r[1] as u32).wrapping_sub(0x1586), n.r[13] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x80285260; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285260(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285260 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x146C), 0u64 as u8);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80285260; return; }
                    cur_pc = 0x80285260;
                } else {
                    cur_pc = 0x80285284;
                }
            }
            0x80285284 => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802852DC;
                } else {
                    cur_pc = 0x802852B4;
                }
            }
            0x802852B4 => {
                cyc += 6;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[15] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802852DC;
                } else {
                    cur_pc = 0x802852CC;
                }
            }
            0x802852CC => {
                cyc += 4;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1468), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x802852E4;
                } else {
                    cur_pc = 0x802852DC;
                }
            }
            0x802852DC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1468), 0u64 as u8);
                cur_pc = 0x802852E4;
            }
            0x802852E4 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802852EC => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x146E)) as u64;
                n.cycles = cyc; n.pc = 0x802852F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802852f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802852F4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), 0u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                if b_taken {
                    cur_pc = 0x8028535C;
                } else {
                    cur_pc = 0x80285308;
                }
            }
            0x80285308 => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1588)) as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.div(n.r[24] as i32, n.r[14] as i32);
                n.r[25] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[25] as u32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x8028533C;
                } else {
                    cur_pc = 0x80285338;
                }
            }
            0x80285338 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80285338); return;
            }
            0x8028533C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[14] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80285354;
                } else {
                    cur_pc = 0x80285348;
                }
            }
            0x80285348 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80285354;
                } else {
                    cur_pc = 0x80285350;
                }
            }
            0x80285350 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80285350); return;
            }
            0x80285354 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80285364;
                } else {
                    cur_pc = 0x8028535C;
                }
            }
            0x8028535C => {
                cyc += 3;
                n.r[8] = 0x64u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[8] as u32);
                cur_pc = 0x80285364;
            }
            0x80285364 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x146D)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802853C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80285374; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285374(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285374 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x1587)) as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.div(n.r[11] as i32, n.r[9] as i32);
                n.r[12] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802853A8;
                } else {
                    cur_pc = 0x802853A4;
                }
            }
            0x802853A4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802853A4); return;
            }
            0x802853A8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802853C0;
                } else {
                    cur_pc = 0x802853B4;
                }
            }
            0x802853B4 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802853C0;
                } else {
                    cur_pc = 0x802853BC;
                }
            }
            0x802853BC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802853BC); return;
            }
            0x802853C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802853D0;
                } else {
                    cur_pc = 0x802853C8;
                }
            }
            0x802853C8 => {
                cyc += 3;
                n.r[13] = 0x64u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                cur_pc = 0x802853D0;
            }
            0x802853D0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x1470)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285434; return;
                } else {
                    cur_pc = 0x802853E0;
                }
            }
            0x802853E0 => {
                cyc += 12;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x1584)) as u64;
                n.r[14] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.div(n.r[14] as i32, n.r[15] as i32);
                n.r[25] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285414; return;
                } else {
                    cur_pc = 0x80285410;
                }
            }
            0x80285410 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80285410); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285414(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285414 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8028542C;
                } else {
                    cur_pc = 0x80285420;
                }
            }
            0x80285420 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8028542C;
                } else {
                    cur_pc = 0x80285428;
                }
            }
            0x80285428 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80285428); return;
            }
            0x8028542C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8028543C;
                } else {
                    cur_pc = 0x80285434;
                }
            }
            0x80285434 => {
                cyc += 3;
                n.r[8] = 0x64u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[8] as u32);
                cur_pc = 0x8028543C;
            }
            0x8028543C => {
                cyc += 10;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0x25u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x1588)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC8B0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB9A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80285464u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x80285464 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB9A8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x1590)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC8C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80285484u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x80285484 => {
                cyc += 11;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB9A8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0x25u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x1587)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC8C8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802854B0u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802854b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802854B0 => {
                cyc += 11;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB9A8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0x25u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[6] = n.r16((n.r[6] as u32).wrapping_sub(0x1584)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC8D8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802854DCu64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x802854DC => {
                cyc += 5;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802854F0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80264A34; return;
            }
            0x802854F0 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFB9A8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC8E8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028550Cu64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6A60; return;
            }
            0x8028550C => {
                cyc += 3;
                n.r[12] = 0x12u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[12] as u32);
                cur_pc = 0x80285514;
            }
            0x80285514 => {
                cyc += 13;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = 0x400u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5804), n.r[13] as u16);
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0x17u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80285514; return; }
                    cur_pc = 0x80285514;
                } else {
                    cur_pc = 0x80285548;
                }
            }
            0x80285548 => {
                cyc += 3;
                n.r[8] = 0xEu64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80285550; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285550(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285550 => {
                cyc += 13;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = 0x400u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3F90), n.r[10] as u16);
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0x12u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80285550; return; }
                    cur_pc = 0x80285550;
                } else {
                    cur_pc = 0x80285584;
                }
            }
            0x80285584 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x802855AC;
                } else {
                    cur_pc = 0x8028559C;
                }
            }
            0x8028559C => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x802855AC;
                } else {
                    cur_pc = 0x802855A4;
                }
            }
            0x802855A4 => {
                cyc += 3;
                n.r[13] = 0x100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                cur_pc = 0x802855AC;
            }
            0x802855AC => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & 0x30Cu64;
                if b_taken {
                    cur_pc = 0x802855D0;
                } else {
                    cur_pc = 0x802855C8;
                }
            }
            0x802855C8 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802855D8;
                } else {
                    cur_pc = 0x802855D0;
                }
            }
            0x802855D0 => {
                cyc += 3;
                n.r[25] = 0x100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                cur_pc = 0x802855D8;
            }
            0x802855D8 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x1598)) as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1588)) as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285604; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802855F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802855f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802855F4 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = n.r[14] | 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80285608;
                } else {
                    cur_pc = 0x80285604;
                }
            }
            0x80285604 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), 0u32);
                cur_pc = 0x80285608;
            }
            0x80285608 => {
                cyc += 23;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[13] as u32).wrapping_add(0x188)) as u64;
                n.r[10] = n.r[9] | 0x80u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r[8] | n.r[10];
                n.w16((n.r[13] as u32).wrapping_add(0x188), n.r[11] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x1F8)) as u64;
                n.r[24] = n.r[25] | n.r[12];
                n.r[14] = n.r[24] | 0x80u64;
                n.r[8] = n.r[9] | n.r[14];
                n.w16((n.r[15] as u32).wrapping_add(0x1F8), n.r[8] as u16);
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x1590)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x15A0)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < n.r[10] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80285674;
                } else {
                    cur_pc = 0x80285664;
                }
            }
            0x80285664 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = n.r[13] | 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285678; return;
                } else {
                    cur_pc = 0x80285674;
                }
            }
            0x80285674 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), 0u32);
                n.cycles = cyc; n.pc = 0x80285678; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285678(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285678 => {
                cyc += 23;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[12] as u32).wrapping_add(0x1A4)) as u64;
                n.r[14] = n.r[9] | 0x80u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r[24] | n.r[14];
                n.w16((n.r[12] as u32).wrapping_add(0x1A4), n.r[8] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x214)) as u64;
                n.r[11] = n.r[15] | n.r[10];
                n.r[13] = n.r[11] | 0x80u64;
                n.r[24] = n.r[9] | n.r[13];
                n.w16((n.r[25] as u32).wrapping_add(0x214), n.r[24] as u16);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1587)) as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x1597)) as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802856E4;
                } else {
                    cur_pc = 0x802856D4;
                }
            }
            0x802856D4 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = n.r[12] | 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802856E8; return;
                } else {
                    cur_pc = 0x802856E4;
                }
            }
            0x802856E4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), 0u32);
                n.cycles = cyc; n.pc = 0x802856E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802856e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802856E8 => {
                cyc += 23;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x1C0)) as u64;
                n.r[13] = n.r[9] | 0x80u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r[11] | n.r[13];
                n.w16((n.r[10] as u32).wrapping_add(0x1C0), n.r[24] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x230)) as u64;
                n.r[8] = n.r[25] | n.r[14];
                n.r[12] = n.r[8] | 0x80u64;
                n.r[11] = n.r[9] | n.r[12];
                n.w16((n.r[15] as u32).wrapping_add(0x230), n.r[11] as u16);
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x1584)) as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x1594)) as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80285754;
                } else {
                    cur_pc = 0x80285744;
                }
            }
            0x80285744 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = n.r[10] | 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285758; return;
                } else {
                    cur_pc = 0x80285754;
                }
            }
            0x80285754 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), 0u32);
                n.cycles = cyc; n.pc = 0x80285758; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285758(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285758 => {
                cyc += 27;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x1DC)) as u64;
                n.r[12] = n.r[9] | 0x80u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r[8] | n.r[12];
                n.w16((n.r[14] as u32).wrapping_add(0x1DC), n.r[11] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x24C)) as u64;
                n.r[24] = n.r[15] | n.r[13];
                n.r[10] = n.r[24] | 0x80u64;
                n.r[8] = n.r[9] | n.r[10];
                n.w16((n.r[25] as u32).wrapping_add(0x24C), n.r[8] as u16);
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[12] as u32).wrapping_add(0x268)) as u64;
                n.r[15] = n.r[14] | 0x80u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r[11] | n.r[15];
                n.w16((n.r[12] as u32).wrapping_add(0x268), n.r[13] as u16);
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7408)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802857DC;
                } else {
                    cur_pc = 0x802857C4;
                }
            }
            0x802857C4 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[2] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[2] as u32) >> 1) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285804; return;
                } else {
                    cur_pc = 0x802857DC;
                }
            }
            0x802857DC => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.divu(n.r[2] as u32, n.r[1] as u32);
                n.r[13] = n.lo;
                n.r[2] = n.r[13];
                n.cycles = cyc; n.pc = 0x80285804; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285804(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285804 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80285814 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xC50)) as u64;
                cur_pc = 0x8028581C;
            }
            0x8028581C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x80285850;
                } else {
                    cur_pc = 0x80285830;
                }
            }
            0x80285830 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC92C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC91C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC8F0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80285850u64;
                n.r[7] = 0x8Cu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80285850 => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF80285860u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC50), n.r[15] as u8);
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80285860 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285894; return;
                } else {
                    cur_pc = 0x80285878;
                }
            }
            0x80285878 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285894; return;
                } else {
                    cur_pc = 0x80285880;
                }
            }
            0x80285880 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80285894u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285894(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285894 => {
                cyc += 12;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802858E4;
                } else {
                    cur_pc = 0x802858C4;
                }
            }
            0x802858C4 => {
                cyc += 6;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[25] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802858E4;
                } else {
                    cur_pc = 0x802858DC;
                }
            }
            0x802858DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802858E8;
                } else {
                    cur_pc = 0x802858E4;
                }
            }
            0x802858E4 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x802858E8;
            }
            0x802858E8 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285A20; return;
                } else {
                    cur_pc = 0x802858F0;
                }
            }
            0x802858F0 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[11] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285A10; return;
                } else {
                    cur_pc = 0x8028591C;
                }
            }
            0x8028591C => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[1] = 0x12340000u64;
                n.r[1] = n.r[1] | 0x5678u64;
                let b_taken = n.r[10] != n.r[1];
                n.r[11] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802859FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80285938; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285938(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285938 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF87650000u64;
                n.r[1] = n.r[1] | 0x4321u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802859FC; return;
                } else {
                    cur_pc = 0x80285948;
                }
            }
            0x80285948 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80285950u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80285950 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8028595Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC93C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8028595C => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4B08)) as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[25] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x26), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x80285994;
                } else {
                    cur_pc = 0x8028598C;
                }
            }
            0x8028598C => {
                cyc += 3;
                n.r[8] = 0x4u64;
                n.w8((n.r[29] as u32).wrapping_add(0x26), n.r[8] as u8);
                cur_pc = 0x80285994;
            }
            0x80285994 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802859A4u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x26)) as u64;
                n.cycles = cyc; n.pc = 0x802C4E58; return;
            }
            0x802859A4 => {
                cyc += 3;
                n.r[1] = if n.r[2] < 0x3Du64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802859D0;
                } else {
                    cur_pc = 0x802859B0;
                }
            }
            0x802859B0 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC9B4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC980)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC954)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802859D0u64;
                n.r[7] = 0xA1u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802859D0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF802859DCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4BF0; return;
            }
            0x802859DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802859E4u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802859e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802859E4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF802859F0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80264C20; return;
            }
            0x802859F0 => {
                cyc += 3;
                n.r[13] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x80285A28;
                } else {
                    cur_pc = 0x802859FC;
                }
            }
            0x802859FC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF80285A08u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80285A08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80285A28;
                } else {
                    cur_pc = 0x80285A10;
                }
            }
            0x80285A10 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80285A18u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80285A18 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80285A28;
                } else {
                    cur_pc = 0x80285A20;
                }
            }
            0x80285A20 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80285A28u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80285A28 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80285A3Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            0x80285A3C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80285A50u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            0x80285A50 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80285A64u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285a64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285A64 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80285A78 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80285A80;
            }
            0x80285A80 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[15] as u32) as u64;
                n.r[25] = ((n.r[5] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[24] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80285A80; return; }
                    cur_pc = 0x80285A80;
                } else {
                    cur_pc = 0x80285AA8;
                }
            }
            0x80285AA8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80285AB0 => {
                cyc += 24;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4A87)) as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = n.r[14] | 0x2u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A87), n.r[15] as u8);
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x54)) as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[15] = ((n.r[14] as u32) << (n.r[13] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r[12] | n.r[15];
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[11] as u32).wrapping_add(0x54), n.r[24] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285b10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285B10 => {
                cyc += 16;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4B44)) as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                n.r[11] = ((n.r[10] as u32) << (n.r[9] as u32 & 31)) as i32 as i64 as u64;
                n.r[12] = n.r[8] & n.r[11];
                let b_taken = n.r[12] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80285B58;
                } else {
                    cur_pc = 0x80285B50;
                }
            }
            0x80285B4C => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                cur_pc = 0x80285B50;
            }
            0x80285B50 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80285B5C;
                } else {
                    cur_pc = 0x80285B58;
                }
            }
            0x80285B58 => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x80285B5C;
            }
            0x80285B5C => {
                cyc += 3;
                n.r[2] = n.r[5];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80285B68 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                cur_pc = 0x80285B70;
            }
            0x80285B70 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & 0x104u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285B9C; return;
                } else {
                    cur_pc = 0x80285B94;
                }
            }
            0x80285B94 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285C8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80285B9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285b9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285B9C => {
                cyc += 12;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80285BEC;
                } else {
                    cur_pc = 0x80285BCC;
                }
            }
            0x80285BCC => {
                cyc += 6;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[25] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80285BEC;
                } else {
                    cur_pc = 0x80285BE4;
                }
            }
            0x80285BE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80285BF0;
                } else {
                    cur_pc = 0x80285BEC;
                }
            }
            0x80285BEC => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80285BF0;
            }
            0x80285BF0 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285C8C; return;
                } else {
                    cur_pc = 0x80285BF8;
                }
            }
            0x80285BF8 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[11] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285C8C; return;
                } else {
                    cur_pc = 0x80285C24;
                }
            }
            0x80285C24 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[14] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285C8C; return;
                } else {
                    cur_pc = 0x80285C3C;
                }
            }
            0x80285C3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80285C44u64;
                n.cycles = cyc; n.pc = 0x802CF5B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285c44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285C44 => {
                cyc += 7;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[10] as u8);
                n.r[4] = 0x0u64;
                n.r[5] = 0x4000u64;
                n.r[31] = 0xFFFFFFFF80285C60u64;
                n.r[6] = 0x3FA00000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x80285C60 => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3AC4), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1467), n.r[25] as u8);
                cur_pc = 0x80285C8C;
            }
            0x80285C8C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80285CA0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF80285CB0u64;
                n.r[4] = 0x47u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x80285CB0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80285CC0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.cycles = cyc; n.pc = 0x80285CE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285ce0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285CE0 => {
                cyc += 12;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x146C)) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x146C)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1464), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285E68; return;
                } else {
                    cur_pc = 0x80285D10;
                }
            }
            0x80285D10 => {
                cyc += 3;
                n.r[16] = n.r[25];
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80285D3C;
                } else {
                    cur_pc = 0x80285D1C;
                }
            }
            0x80285D1C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285D7C; return;
                } else {
                    cur_pc = 0x80285D24;
                }
            }
            0x80285D24 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285DBC; return;
                } else {
                    cur_pc = 0x80285D2C;
                }
            }
            0x80285D2C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285E04; return;
                } else {
                    cur_pc = 0x80285D34;
                }
            }
            0x80285D34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285E68; return;
                } else {
                    cur_pc = 0x80285D3C;
                }
            }
            0x80285D3C => {
                cyc += 13;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x1470)) as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x1584)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[17] = n.r[9] ^ n.r[10];
                n.r[17] = if n.r[17] < 0x1u64 { 1 } else { 0 };
                n.r[11] = n.r[17] & 0xFFu64;
                n.r[17] = n.r[11];
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x146C), n.r[17] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285E68; return;
                } else {
                    cur_pc = 0x80285D70;
                }
            }
            0x80285D70 => {
                cyc += 3;
                n.r[13] = 0x39u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285E68; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80285D7C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285d7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285D7C => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x146D)) as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1587)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[17] = n.r[14] ^ n.r[24];
                n.r[17] = if n.r[17] < 0x1u64 { 1 } else { 0 };
                n.r[15] = n.r[17] & 0xFFu64;
                n.r[17] = n.r[15];
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x146C), n.r[17] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285E68; return;
                } else {
                    cur_pc = 0x80285DB0;
                }
            }
            0x80285DB0 => {
                cyc += 3;
                n.r[25] = 0x3Au64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285E68; return;
                } else {
                    cur_pc = 0x80285DBC;
                }
            }
            0x80285DBC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80285DC4u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            0x80285DC4 => {
                cyc += 13;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x146E)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1588)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[17] = n.r[9] ^ n.r[10];
                n.r[17] = if n.r[17] < 0x1u64 { 1 } else { 0 };
                n.r[11] = n.r[17] & 0xFFu64;
                n.r[17] = n.r[11];
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x146C), n.r[17] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285E68; return;
                } else {
                    cur_pc = 0x80285DF8;
                }
            }
            0x80285DF8 => {
                cyc += 3;
                n.r[13] = 0x3Bu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285E68; return;
                } else {
                    cur_pc = 0x80285E04;
                }
            }
            0x80285E04 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFEB94)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[14] as u32) as u64;
                n.r[24] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[24];
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285E40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80285E20; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285e20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285E20 => {
                cyc += 5;
                n.r[16] = n.r8((n.r[14] as u32).wrapping_add(0x2)) as u64;
                n.r[15] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[15];
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x80285E40;
                } else {
                    cur_pc = 0x80285E34;
                }
            }
            0x80285E34 => {
                cyc += 4;
                n.r[16] = n.r8((n.r[14] as u32).wrapping_add(0x1)) as u64;
                n.r[8] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[8];
                cur_pc = 0x80285E40;
            }
            0x80285E40 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[17] = n.r[16] & 0xFFu64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x146C), n.r[17] as u8);
                if b_taken {
                    cur_pc = 0x80285E68;
                } else {
                    cur_pc = 0x80285E58;
                }
            }
            0x80285E58 => {
                cyc += 5;
                n.r[9] = 0x3Cu64;
                n.r[10] = 0xC6u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                cur_pc = 0x80285E68;
            }
            0x80285E68 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285CE0; return;
                } else {
                    cur_pc = 0x80285E7C;
                }
            }
            0x80285E7C => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285EE0; return;
                } else {
                    cur_pc = 0x80285E8C;
                }
            }
            0x80285E8C => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285EC0; return;
                } else {
                    cur_pc = 0x80285E9C;
                }
            }
            0x80285E9C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80285EA4u64;
                n.cycles = cyc; n.pc = 0x8026B10C; return;
            }
            0x80285EA4 => {
                cyc += 3;
                n.r[15] = n.r[2] & 0x8000u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80285EC0; return;
                } else {
                    cur_pc = 0x80285EB0;
                }
            }
            0x80285EB0 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = n.r[4] | 0x8000u64;
                n.r[31] = 0xFFFFFFFF80285EC0u64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285ec0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285EC0 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80285EE0;
                } else {
                    cur_pc = 0x80285ECC;
                }
            }
            0x80285ECC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[31] = 0xFFFFFFFF80285EE0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80285EE0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80285EF4 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF80285F14u64;
                n.r[4] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028604C; return;
            }
            0x80285F14 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF80285F20u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            0x80285F20 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80285F3Cu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x158C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802852EC; return;
            }
            0x80285F3C => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x158C), n.r[11] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80285F68u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80285f68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80285F68 => {
                cyc += 33;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x2A0)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r[13] & n.r[1];
                n.w16((n.r[12] as u32).wrapping_add(0x2A0), n.r[14] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x2A0)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[25] = n.r[24] | 0x800u64;
                n.w16((n.r[15] as u32).wrapping_add(0x2A0), n.r[25] as u16);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x284)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & n.r[1];
                n.w16((n.r[8] as u32).wrapping_add(0x284), n.r[10] as u16);
                n.r[13] = n.r16((n.r[11] as u32).wrapping_add(0x284)) as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[14] = n.r[13] | 0x800u64;
                n.w16((n.r[11] as u32).wrapping_add(0x284), n.r[14] as u16);
                n.r[24] = n.r16((n.r[12] as u32).wrapping_add(0x1DC)) as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[25] = n.r[24] | 0x1u64;
                n.w16((n.r[12] as u32).wrapping_add(0x1DC), n.r[25] as u16);
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x1DC)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFF7FFu64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r[9] & n.r[1];
                cur_pc = 0x80285FE8;
            }
            0x80285FE8 => {
                cyc += 11;
                n.w16((n.r[15] as u32).wrapping_add(0x1DC), n.r[10] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[8] = 0x11u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[13] as u32).wrapping_add(0xC0), n.r[8] as u16);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[14] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[4] = 0x8006u64;
                n.r[24] = n.r[11] | 0x80u64;
                n.r[31] = 0xFFFFFFFF80286014u64;
                n.w32((n.r[14] as u32).wrapping_add(0xB0), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

