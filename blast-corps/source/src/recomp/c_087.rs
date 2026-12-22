// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80294FE8 {
            if v_pc < 0x80294788 {
                if v_pc < 0x8029437C {
                    if v_pc < 0x802941A0 {
                        if v_pc >= 0x80294040 && v_pc <= 0x802940C0 { f_80294040(n); }
                        else                         if v_pc >= 0x802940D4 && v_pc <= 0x80294110 { f_802940d4(n); }
                        else                         if v_pc >= 0x80294120 && v_pc <= 0x80294190 { f_80294120(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802941A0 && v_pc <= 0x80294210 { f_802941a0(n); }
                        else                         if v_pc >= 0x80294220 && v_pc <= 0x80294260 { f_80294220(n); }
                        else                         if v_pc >= 0x80294274 && v_pc <= 0x80294274 { f_80294274(n); }
                        else                         if v_pc >= 0x802942F4 && v_pc <= 0x80294368 { f_802942f4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80294544 {
                        if v_pc >= 0x8029437C && v_pc <= 0x8029437C { f_8029437c(n); }
                        else                         if v_pc >= 0x802943FC && v_pc <= 0x80294470 { f_802943fc(n); }
                        else                         if v_pc >= 0x80294484 && v_pc <= 0x80294484 { f_80294484(n); }
                        else                         if v_pc >= 0x80294504 && v_pc <= 0x80294504 { f_80294504(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80294544 && v_pc <= 0x80294544 { f_80294544(n); }
                        else                         if v_pc >= 0x802945C4 && v_pc <= 0x80294650 { f_802945c4(n); }
                        else                         if v_pc >= 0x80294658 && v_pc <= 0x80294658 { f_80294658(n); }
                        else                         if v_pc >= 0x802946D8 && v_pc <= 0x8029476C { f_802946d8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80294B64 {
                    if v_pc < 0x80294940 {
                        if v_pc >= 0x80294788 && v_pc <= 0x80294818 { f_80294788(n); }
                        else                         if v_pc >= 0x8029482C && v_pc <= 0x80294840 { f_8029482c(n); }
                        else                         if v_pc >= 0x802948C0 && v_pc <= 0x802948C0 { f_802948c0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80294940 && v_pc <= 0x802949B0 { f_80294940(n); }
                        else                         if v_pc >= 0x802949C8 && v_pc <= 0x80294A30 { f_802949c8(n); }
                        else                         if v_pc >= 0x80294A48 && v_pc <= 0x80294AB0 { f_80294a48(n); }
                        else                         if v_pc >= 0x80294AC8 && v_pc <= 0x80294B48 { f_80294ac8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80294DC4 {
                        if v_pc >= 0x80294B64 && v_pc <= 0x80294BF0 { f_80294b64(n); }
                        else                         if v_pc >= 0x80294BF4 && v_pc <= 0x80294C74 { f_80294bf4(n); }
                        else                         if v_pc >= 0x80294C84 && v_pc <= 0x80294D14 { f_80294c84(n); }
                        else                         if v_pc >= 0x80294D24 && v_pc <= 0x80294D98 { f_80294d24(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80294DC4 && v_pc <= 0x80294E30 { f_80294dc4(n); }
                        else                         if v_pc >= 0x80294E68 && v_pc <= 0x80294F00 { f_80294e68(n); }
                        else                         if v_pc >= 0x80294F08 && v_pc <= 0x80294F50 { f_80294f08(n); }
                        else                         if v_pc >= 0x80294F68 && v_pc <= 0x80294F68 { f_80294f68(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802957F8 {
                if v_pc < 0x80295394 {
                    if v_pc < 0x802951B8 {
                        if v_pc >= 0x80294FE8 && v_pc <= 0x80294FE8 { f_80294fe8(n); }
                        else                         if v_pc >= 0x80295068 && v_pc <= 0x802950F8 { f_80295068(n); }
                        else                         if v_pc >= 0x80295110 && v_pc <= 0x8029516C { f_80295110(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802951B8 && v_pc <= 0x802951E4 { f_802951b8(n); }
                        else                         if v_pc >= 0x80295218 && v_pc <= 0x80295218 { f_80295218(n); }
                        else                         if v_pc >= 0x80295298 && v_pc <= 0x80295298 { f_80295298(n); }
                        else                         if v_pc >= 0x80295318 && v_pc <= 0x80295378 { f_80295318(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802955C4 {
                        if v_pc >= 0x80295394 && v_pc <= 0x802953D8 { f_80295394(n); }
                        else                         if v_pc >= 0x802953E4 && v_pc <= 0x80295464 { f_802953e4(n); }
                        else                         if v_pc >= 0x80295488 && v_pc <= 0x80295504 { f_80295488(n); }
                        else                         if v_pc >= 0x80295518 && v_pc <= 0x802955B8 { f_80295518(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802955C4 && v_pc <= 0x80295654 { f_802955c4(n); }
                        else                         if v_pc >= 0x80295678 && v_pc <= 0x802956AC { f_80295678(n); }
                        else                         if v_pc >= 0x802956F8 && v_pc <= 0x8029572C { f_802956f8(n); }
                        else                         if v_pc >= 0x80295778 && v_pc <= 0x802957AC { f_80295778(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80295C88 {
                    if v_pc < 0x80295A48 {
                        if v_pc >= 0x802957F8 && v_pc <= 0x8029582C { f_802957f8(n); }
                        else                         if v_pc >= 0x8029586C && v_pc <= 0x8029590C { f_8029586c(n); }
                        else                         if v_pc >= 0x80295914 && v_pc <= 0x80295974 { f_80295914(n); }
                        else                         if v_pc >= 0x802959B8 && v_pc <= 0x80295A38 { f_802959b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80295A48 && v_pc <= 0x80295AD8 { f_80295a48(n); }
                        else                         if v_pc >= 0x80295AE0 && v_pc <= 0x80295B68 { f_80295ae0(n); }
                        else                         if v_pc >= 0x80295B84 && v_pc <= 0x80295BF4 { f_80295b84(n); }
                        else                         if v_pc >= 0x80295C14 && v_pc <= 0x80295C70 { f_80295c14(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80295EC4 {
                        if v_pc >= 0x80295C88 && v_pc <= 0x80295CF0 { f_80295c88(n); }
                        else                         if v_pc >= 0x80295CF8 && v_pc <= 0x80295D58 { f_80295cf8(n); }
                        else                         if v_pc >= 0x80295D90 && v_pc <= 0x80295E28 { f_80295d90(n); }
                        else                         if v_pc >= 0x80295E38 && v_pc <= 0x80295E5C { f_80295e38(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80295EC4 && v_pc <= 0x80295EC4 { f_80295ec4(n); }
                        else                         if v_pc >= 0x80295EFC && v_pc <= 0x80295EFC { f_80295efc(n); }
                        else                         if v_pc >= 0x80295F7C && v_pc <= 0x80295F7C { f_80295f7c(n); }
                        else                         if v_pc >= 0x80295FFC && v_pc <= 0x80295FFC { f_80295ffc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80294040 || nxt > 0x80295FFC { return; }
    }
}

pub fn f_80294040(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294040 => {
                cyc += 2;
                n.w32(n.r[8] as u32, 0u32);
                cur_pc = 0x80294044;
            }
            0x80294044 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x1608)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[10] as u32);
                let b_taken = (n.r[14] as i64) > 0;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x8029408C;
                } else {
                    cur_pc = 0x80294078;
                }
            }
            0x80294078 => {
                cyc += 5;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[12] as u32, n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x8029409C;
                } else {
                    cur_pc = 0x8029408C;
                }
            }
            0x8029408C => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[11] as u8);
                cur_pc = 0x8029409C;
            }
            0x8029409C => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x1), n.r[13] as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802940D4; return;
                } else {
                    cur_pc = 0x802940C0;
                }
            }
            0x802940C0 => {
                cyc += 5;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[8] as u32).wrapping_add(0x2), n.r[12] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802940E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802940D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802940d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802940D4 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x2), n.r[25] as u8);
                cur_pc = 0x802940E4;
            }
            0x802940E4 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80294110;
                } else {
                    cur_pc = 0x802940FC;
                }
            }
            0x802940FC => {
                cyc += 5;
                n.r[10] = ((n.r[15] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_add(0x3), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294120; return;
                } else {
                    cur_pc = 0x80294110;
                }
            }
            0x80294110 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x3), n.r[11] as u8);
                n.cycles = cyc; n.pc = 0x80294120; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294120(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294120 => {
                cyc += 29;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x32B8));
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.fpu_w(32, 6, 4);
                n.r[9] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE980)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 6, 0);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_d(3, 16, 8, 10);
                n.fpu_d(32, 18, 16, 0);
                n.fpu_s(2, 4, 18, 18);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x35B0));
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.fpu_s(2, 6, 4, 18);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x35AC));
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x35A8));
                n.r[24] = n.r8(n.r[10] as u32) as u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x80294190;
            }
            0x80294190 => {
                cyc += 5;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802941A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802941a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802941A0 => {
                cyc += 29;
                n.r[13] = n.r16((n.r[25] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[13] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x1)) as u64;
                n.fpu_s(6, 12, 10, 0);
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[12] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[8] as u32);
                n.fpu_w(32, 4, 16);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x38));
                n.r[13] = n.r8((n.r[25] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[10] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.fpu_mtc1(18, n.r[24] as u32);
                cur_pc = 0x80294210;
            }
            0x80294210 => {
                cyc += 5;
                n.fpu_w(32, 6, 18);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x34));
                n.r[8] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80294220; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294220(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294220 => {
                cyc += 10;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_w(32, 16, 8);
                n.r[31] = 0xFFFFFFFF80294248u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x30));
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x80294248 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x38));
                n.r[31] = 0xFFFFFFFF80294254u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x80294254 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x34));
                n.r[31] = 0xFFFFFFFF80294260u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x80294260 => {
                cyc += 5;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x38));
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80294274u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80294840; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294274(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294274 => {
                cyc += 33;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x8C));
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[12] as u32) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFE980)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[14] as u32);
                n.fpu_w(32, 18, 4);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.fpu_s(6, 12, 18, 0);
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[9] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.fpu_mtc1(6, n.r[25] as u32);
                n.fpu_w(32, 8, 6);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x38));
                n.cycles = cyc; n.pc = 0x802942F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802942f4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802942F4 => {
                cyc += 23;
                n.r[11] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[10] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.fpu_mtc1(16, n.r[8] as u32);
                n.fpu_w(32, 10, 16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x34));
                n.r[9] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_w(32, 6, 4);
                n.r[31] = 0xFFFFFFFF80294350u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x30));
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x80294350 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x38));
                n.r[31] = 0xFFFFFFFF8029435Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x8029435C => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x34));
                n.r[31] = 0xFFFFFFFF80294368u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x80294368 => {
                cyc += 5;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x38));
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029437Cu64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80294840; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029437c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029437C => {
                cyc += 33;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x88));
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[12] as u32) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE980)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[14] as u32);
                n.fpu_w(32, 16, 8);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.fpu_s(6, 12, 16, 0);
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.fpu_mtc1(10, n.r[25] as u32);
                n.fpu_w(32, 4, 10);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x38));
                n.cycles = cyc; n.pc = 0x802943FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802943fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802943FC => {
                cyc += 23;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[10] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_w(32, 18, 6);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x34));
                n.r[24] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_w(32, 10, 8);
                n.r[31] = 0xFFFFFFFF80294458u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x30));
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x80294458 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x38));
                n.r[31] = 0xFFFFFFFF80294464u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x80294464 => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x34));
                n.r[31] = 0xFFFFFFFF80294470u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A2E8; return;
            }
            0x80294470 => {
                cyc += 5;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x38));
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80294484u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80294840; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294484(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294484 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x84));
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[12] as u32) as u64;
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x1)) as u64;
                n.r[9] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFE980)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[11] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[8] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as u64;
                n.fpu_mtc1(4, n.r[14] as u32);
                n.fpu_mtc1(6, n.r[25] as u32);
                n.r[14] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80294504; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294504(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294504 => {
                cyc += 16;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[24] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.fpu_w(32, 12, 4);
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_mtc1(18, n.r[24] as u32);
                n.fpu_w(32, 8, 8);
                n.fpu_w(32, 18, 18);
                n.r[7] = n.fpu_mfc1(8);
                n.fpu_w(32, 14, 6);
                n.r[6] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF80294544u64;
                n.cycles = cyc; n.pc = 0x80294840; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294544(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294544 => {
                cyc += 33;
                n.fpu_s(13, 10, 0, 0);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.fpu_mfc1(10);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE980)) as i32 as i64 as u64;
                n.w16(n.r[12] as u32, n.r[24] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[25] as u32) as u64;
                n.r[12] = n.r8((n.r[25] as u32).wrapping_add(0x1)) as u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[10] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r8((n.r[25] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = n.r8((n.r[25] as u32).wrapping_add(0x3)) as u64;
                n.fpu_mtc1(16, n.r[24] as u32);
                n.fpu_mtc1(4, n.r[14] as u32);
                n.r[24] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802945C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802945c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802945C4 => {
                cyc += 19;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.fpu_w(32, 12, 16);
                n.fpu_mtc1(18, n.r[12] as u32);
                n.fpu_mtc1(6, n.r[11] as u32);
                n.fpu_w(32, 18, 18);
                n.fpu_w(32, 6, 6);
                n.r[7] = n.fpu_mfc1(18);
                n.fpu_w(32, 14, 4);
                n.r[6] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF80294610u64;
                n.cycles = cyc; n.pc = 0x80294840; return;
            }
            0x80294610 => {
                cyc += 14;
                n.fpu_s(13, 8, 0, 0);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF80300000u64;
                n.r[11] = n.fpu_mfc1(8);
                n.w16(n.r[25] as u32, n.r[11] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x15FF)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294658; return;
                } else {
                    cur_pc = 0x80294648;
                }
            }
            0x80294648 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294728; return;
                } else {
                    cur_pc = 0x80294650;
                }
            }
            0x80294650 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294750; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80294658; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294658(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294658 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[15] as u32) as u64;
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x1)) as u64;
                n.r[10] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE980)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[25] = n.r8((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.r[12] = n.r8((n.r[15] as u32).wrapping_add(0x3)) as u64;
                n.fpu_mtc1(10, n.r[13] as u32);
                n.fpu_mtc1(16, n.r[8] as u32);
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802946D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802946d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802946D8 => {
                cyc += 15;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.fpu_w(32, 12, 10);
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_mtc1(4, n.r[24] as u32);
                n.fpu_w(32, 6, 6);
                n.fpu_w(32, 4, 4);
                n.r[7] = n.fpu_mfc1(6);
                n.fpu_w(32, 14, 16);
                n.r[6] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80294714u64;
                n.cycles = cyc; n.pc = 0x80294840; return;
            }
            0x80294714 => {
                cyc += 5;
                n.fpu_s(13, 18, 0, 0);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[24] = n.fpu_mfc1(18);
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[15] as u32, n.r[24] as u16);
                if b_taken {
                    cur_pc = 0x80294750;
                } else {
                    cur_pc = 0x80294728;
                }
            }
            0x80294728 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0xA2)) as i16 as i64 as u64;
                n.r[10] = n.r16(n.r[12] as u32) as i16 as i64 as u64;
                n.r[11] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80294750u64;
                n.r[5] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027EED8; return;
            }
            0x80294750 => {
                cyc += 7;
                n.fpu_mtc1(8, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8029476Cu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8029476C => {
                cyc += 7;
                n.fpu_mtc1(10, 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[31] = 0xFFFFFFFF80294788u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294788(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294788 => {
                cyc += 5;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[4] = n.r[9];
                n.r[6] = n.r[9];
                n.r[31] = 0xFFFFFFFF8029479Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x8029479C => {
                cyc += 8;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802947BCu64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x802947BC => {
                cyc += 5;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[4] = n.r[14];
                n.r[6] = n.r[14];
                n.r[31] = 0xFFFFFFFF802947D0u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x802947D0 => {
                cyc += 18;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[10] = n.r16(n.r[12] as u32) as i16 as i64 as u64;
                n.r[25] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.fpu_mtc1(18, n.r[25] as u32);
                n.fpu_w(32, 4, 4);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 6);
                n.r[5] = n.fpu_mfc1(4);
                n.fpu_w(32, 18, 18);
                n.r[6] = n.fpu_mfc1(6);
                n.r[7] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF80294818u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x80294818 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[5] = n.r[11];
                n.r[31] = 0xFFFFFFFF8029482Cu64;
                n.r[6] = n.r[11];
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029482c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029482C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80294840 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[7] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_lwc1(4, n.r[14] as u32);
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x10));
                n.fpu_lwc1(18, (n.r[14] as u32).wrapping_add(0x20));
                n.fpu_s(2, 6, 4, 12);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.fpu_s(2, 10, 8, 14);
                n.fpu_s(0, 16, 6, 10);
                n.fpu_s(2, 8, 18, 4);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x30));
                n.fpu_s(0, 6, 16, 8);
                n.fpu_s(2, 16, 10, 18);
                n.fpu_s(0, 8, 16, 6);
                n.fpu_s(13, 10, 8, 0);
                n.r[24] = n.fpu_mfc1(10);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[24] as u32);
                n.fpu_lwc1(16, (n.r[14] as u32).wrapping_add(0x4));
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x14));
                n.fpu_s(2, 6, 16, 12);
                n.fpu_s(2, 10, 8, 14);
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x24));
                n.fpu_s(0, 16, 6, 10);
                n.fpu_s(2, 6, 8, 4);
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x34));
                n.cycles = cyc; n.pc = 0x802948C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802948c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802948C0 => {
                cyc += 33;
                n.fpu_s(0, 10, 16, 6);
                n.fpu_s(2, 16, 8, 18);
                n.fpu_s(0, 6, 16, 10);
                n.fpu_s(13, 8, 6, 0);
                n.r[8] = n.fpu_mfc1(8);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[8] as u32);
                n.fpu_lwc1(16, (n.r[14] as u32).wrapping_add(0x8));
                n.fpu_lwc1(6, (n.r[14] as u32).wrapping_add(0x18));
                n.fpu_s(2, 10, 16, 12);
                n.fpu_s(2, 8, 6, 14);
                n.fpu_lwc1(6, (n.r[14] as u32).wrapping_add(0x28));
                n.fpu_s(0, 16, 10, 8);
                n.fpu_s(2, 10, 6, 4);
                n.fpu_lwc1(6, (n.r[14] as u32).wrapping_add(0x38));
                n.fpu_s(0, 8, 16, 10);
                n.fpu_s(2, 16, 6, 18);
                n.fpu_s(0, 10, 16, 8);
                n.fpu_s(13, 6, 10, 0);
                n.r[10] = n.fpu_mfc1(6);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.fpu_lwc1(16, (n.r[14] as u32).wrapping_add(0xC));
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x1C));
                n.fpu_s(2, 8, 16, 12);
                n.fpu_s(2, 6, 10, 14);
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x2C));
                n.fpu_s(0, 16, 8, 6);
                n.fpu_s(2, 8, 10, 4);
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x3C));
                n.cycles = cyc; n.pc = 0x80294940; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294940(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294940 => {
                cyc += 28;
                n.fpu_s(2, 4, 10, 18);
                n.fpu_mtc1(10, n.r[24] as u32);
                n.fpu_s(0, 6, 16, 8);
                n.fpu_w(32, 18, 10);
                n.fpu_s(0, 16, 4, 6);
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x35A8));
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x35AC));
                n.fpu_s(13, 8, 16, 0);
                n.fpu_mtc1(16, n.r[8] as u32);
                n.fpu_s(2, 6, 18, 4);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.fpu_mfc1(8);
                n.w32(n.r[29] as u32, n.r[12] as u32);
                n.fpu_w(32, 8, 16);
                n.fpu_mtc1(16, n.r[10] as u32);
                n.fpu_s(2, 18, 10, 8);
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x35B0));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 16);
                n.fpu_mtc1(16, n.r[12] as u32);
                n.fpu_s(0, 4, 6, 18);
                n.fpu_s(2, 6, 8, 10);
                n.fpu_w(32, 8, 16);
                n.fpu_s(0, 18, 4, 6);
                let j_tgt = n.r[31] as u32;
                n.fpu_s(0, 0, 18, 8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802949B0 => {
                cyc += 7;
                n.r[14] = ((n.r[4] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x1604));
                n.cycles = cyc; n.pc = 0x802949C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802949c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802949C8 => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.fpu_s(7, 6, 4, 0);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_swc1(6, n.r[15] as u32);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x4));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 10, 8, 0);
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.fpu_d(2, 18, 10, 16);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_mtc1(10, 0u32);
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[24] as u32).wrapping_add(0x4));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x4));
                cur_pc = 0x80294A30;
            }
            0x80294A30 => {
                cyc += 7;
                n.r[1] = 0x40080000u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.fpu_s(7, 8, 6, 0);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[25] as u32).wrapping_add(0x8));
                n.fpu_swc1(10, (n.r[8] as u32).wrapping_add(0xC));
                n.cycles = cyc; n.pc = 0x80294A48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294a48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294A48 => {
                cyc += 27;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4));
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_s(33, 4, 18, 0);
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.fpu_d(1, 6, 16, 4);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_d(32, 8, 6, 0);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[9] as u32).wrapping_add(0x10));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_mtc1(8, 0u32);
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.fpu_s(33, 18, 10, 0);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_d(1, 4, 18, 16);
                n.r[1] = 0x40000000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.fpu_d(32, 6, 4, 0);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(5, n.r[1] as u32);
                cur_pc = 0x80294AB0;
            }
            0x80294AB0 => {
                cyc += 7;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[10] as u32).wrapping_add(0x14));
                n.fpu_swc1(8, (n.r[11] as u32).wrapping_add(0x18));
                n.fpu_swc1(10, (n.r[12] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4));
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.cycles = cyc; n.pc = 0x80294AC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294ac8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294AC8 => {
                cyc += 27;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_s(33, 16, 18, 0);
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.fpu_d(1, 6, 16, 4);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0x40080000u64;
                n.fpu_d(32, 8, 6, 0);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(7, n.r[1] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[13] as u32).wrapping_add(0x20));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x4));
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_s(33, 18, 10, 0);
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.fpu_d(2, 4, 18, 16);
                n.fpu_mtc1(16, 0u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCA10)) as i32 as i64 as u64;
                n.fpu_d(1, 8, 6, 4);
                n.fpu_d(32, 10, 8, 0);
                n.fpu_swc1(10, (n.r[14] as u32).wrapping_add(0x24));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4));
                cur_pc = 0x80294B30;
            }
            0x80294B30 => {
                cyc += 7;
                n.fpu_mtc1(10, 0u32);
                n.fpu_swc1(18, (n.r[15] as u32).wrapping_add(0x28));
                n.fpu_swc1(16, (n.r[24] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_mtc1(18, 0u32);
                n.fpu_swc1(6, (n.r[25] as u32).wrapping_add(0x30));
                cur_pc = 0x80294B48;
            }
            0x80294B48 => {
                cyc += 7;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x4));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_s(7, 8, 4, 0);
                n.fpu_swc1(8, (n.r[8] as u32).wrapping_add(0x34));
                n.fpu_swc1(10, (n.r[9] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.fpu_swc1(18, (n.r[10] as u32).wrapping_add(0x3C));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294b64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294B64 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80294BA0;
                } else {
                    cur_pc = 0x80294B8C;
                }
            }
            0x80294B8C => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[8] as u32);
                cur_pc = 0x80294BA0;
            }
            0x80294BA0 => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294BF4; return;
                } else {
                    cur_pc = 0x80294BBC;
                }
            }
            0x80294BBC => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294BF4; return;
                } else {
                    cur_pc = 0x80294BCC;
                }
            }
            0x80294BCC => {
                cyc += 9;
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294BF4; return;
                } else {
                    cur_pc = 0x80294BF0;
                }
            }
            0x80294BF0 => {
                cyc += 2;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80294BF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294bf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294BF4 => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_mtc1(6, 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[11] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[11] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_w(32, 4, 4);
                n.r[5] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80294C28u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80294C28 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w16(n.r[12] as u32, 0u64 as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w16(n.r[13] as u32, 0u64 as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16(n.r[15] as u32, 0u64 as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80294C50 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7430)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80294C84; return;
                } else {
                    cur_pc = 0x80294C74;
                }
            }
            0x80294C74 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80294C84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294c84(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294C84 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x40A00000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_w(32, 6, 4);
                n.r[31] = 0xFFFFFFFF80294CA8u64;
                n.fpu_s(3, 12, 6, 8);
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            0x80294CA8 => {
                cyc += 27;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[5] = 0x0u64;
                n.w16(n.r[10] as u32, 0u64 as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.w16(n.r[11] as u32, 0u64 as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[12] as u32);
                n.fpu_w(32, 16, 10);
                n.fpu_s(2, 4, 16, 18);
                n.fpu_s(13, 6, 4, 0);
                n.r[14] = n.fpu_mfc1(6);
                n.w16(n.r[24] as u32, n.r[14] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_w(32, 8, 8);
                n.r[6] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF80294D14u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x80294D14 => {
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

pub fn f_80294d24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294D24 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7430)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[6] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[7] as u32);
                if b_taken {
                    cur_pc = 0x80294D5C;
                } else {
                    cur_pc = 0x80294D48;
                }
            }
            0x80294D48 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[8] as u32);
                cur_pc = 0x80294D5C;
            }
            0x80294D5C => {
                cyc += 15;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x32B0));
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[6] = 0x3E4C0000u64;
                n.r[7] = 0x3F330000u64;
                n.fpu_mtc1(4, n.r[10] as u32);
                n.r[7] = n.r[7] | 0x3333u64;
                n.r[6] = n.r[6] | 0xCCCDu64;
                n.fpu_w(32, 4, 4);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80294D98u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80294D98 => {
                cyc += 11;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = 0x42B40000u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80294DC4u64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294dc4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294DC4 => {
                cyc += 23;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x34));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.fpu_s(13, 10, 8, 0);
                n.r[24] = n.fpu_mfc1(10);
                n.w16(n.r[25] as u32, n.r[24] as u16);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x30));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[15] = n.fpu_mfc1(18);
                n.w16(n.r[9] as u32, n.r[15] as u16);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[11] = n.fpu_mfc1(6);
                n.w16(n.r[12] as u32, n.r[11] as u16);
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80294E20u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x80294E20 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80294E30 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80050000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x5400u64;
                n.r[24] = 0xFFFFFFFF80060000u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x5400u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF80294E68u64;
                n.r[4] = 0xFFFFu64;
                n.cycles = cyc; n.pc = 0x80286038; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294e68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294E68 => {
                cyc += 8;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3578), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3583), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80294E88 => {
                cyc += 12;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3580), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x359E), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_sub(0x3574), 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80294EB8 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3583)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80294EF8;
                } else {
                    cur_pc = 0x80294EC8;
                }
            }
            0x80294EC8 => {
                cyc += 13;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x359F), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x357C), n.r[24] as u32);
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x3584)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3588), 0u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3582), n.r[25] as u8);
                cur_pc = 0x80294EF8;
            }
            0x80294EF8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80294F00 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80294F08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294f08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294F08 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & 0x104u64;
                if b_taken {
                    cur_pc = 0x80294F2C;
                } else {
                    cur_pc = 0x80294F24;
                }
            }
            0x80294F24 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295110; return;
                } else {
                    cur_pc = 0x80294F2C;
                }
            }
            0x80294F2C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x3580)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80294F50;
                } else {
                    cur_pc = 0x80294F40;
                }
            }
            0x80294F40 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3580), n.r[9] as u32);
                cur_pc = 0x80294F50;
            }
            0x80294F50 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < 0xCCCu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802950F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80294F68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294f68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294F68 => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[12] as u32);
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80294FE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80294fe8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80294FE8 => {
                cyc += 33;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0xC), n.r[25] as u16);
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80295068; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295068(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295068 => {
                cyc += 33;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0xE), n.r[9] as u16);
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x10), n.r[13] as u16);
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x3580)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x12), n.r[25] as u16);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                cur_pc = 0x802950E8;
            }
            0x802950E8 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295110; return;
                } else {
                    cur_pc = 0x802950F8;
                }
            }
            0x802950F8 => {
                cyc += 6;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3574), n.r[15] as u8);
                n.r[31] = 0xFFFFFFFF80295110u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCD60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295110(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295110 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80295120 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x359F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295378; return;
                } else {
                    cur_pc = 0x80295148;
                }
            }
            0x80295148 => {
                cyc += 9;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029516Cu64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x56)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80295394; return;
            }
            0x8029516C => {
                cyc += 19;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3584)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0xF30)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x54)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x52)) as i16 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x14C0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x56)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF802951B8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802AA6D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802951b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802951B8 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBC000000u64;
                n.r[8] = n.r[8] | 0x1806u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF802951E4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x24FC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802951E4 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBC000000u64;
                n.r[13] = n.r[13] | 0x1C06u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF80295218u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x2500)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295218(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295218 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = 0x1000000u64;
                n.r[8] = n.r[8] | 0x40u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0x2000000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x14C0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFB000000u64;
                n.r[12] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFA000000u64;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80295298; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295298(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295298 => {
                cyc += 32;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFF64u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF80295318u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x24F8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295318(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295318 => {
                cyc += 25;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = 0x1020000u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = 0x2000000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80295378;
            }
            0x80295378 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295394(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295394 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x357C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295488; return;
                } else {
                    cur_pc = 0x802953D8;
                }
            }
            0x802953D8 => {
                cyc += 3;
                n.r[1] = 0x2000u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295488; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802953E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802953e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802953E4 => {
                cyc += 33;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.w16(n.r[14] as u32, n.r[13] as u16);
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80310000u64;
                cur_pc = 0x80295464;
            }
            0x80295464 => {
                cyc += 9;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[8] as u16);
                n.r[10] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.w16(n.r[12] as u32, n.r[11] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x357C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295914; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80295488; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295488(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295488 => {
                cyc += 10;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295548; return;
                } else {
                    cur_pc = 0x802954B0;
                }
            }
            0x802954B0 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[13] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80295504;
                } else {
                    cur_pc = 0x802954E8;
                }
            }
            0x802954E8 => {
                cyc += 4;
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80295504;
                } else {
                    cur_pc = 0x802954F8;
                }
            }
            0x802954F8 => {
                cyc += 3;
                n.r[14] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295518; return;
                } else {
                    cur_pc = 0x80295504;
                }
            }
            0x80295504 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3588), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80295518; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295518(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295518 => {
                cyc += 9;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80295548;
                } else {
                    cur_pc = 0x8029553C;
                }
            }
            0x8029553C => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802954B0; return;
                } else {
                    cur_pc = 0x80295548;
                }
            }
            0x80295548 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), 0u64 as u8);
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802955F0; return;
                } else {
                    cur_pc = 0x80295578;
                }
            }
            0x80295578 => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[9] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802955B8;
                } else {
                    cur_pc = 0x802955AC;
                }
            }
            0x802955AC => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802955C4; return;
                } else {
                    cur_pc = 0x802955B8;
                }
            }
            0x802955B8 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802955C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802955c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802955C4 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802955F0;
                } else {
                    cur_pc = 0x802955E4;
                }
            }
            0x802955E4 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295578; return;
                } else {
                    cur_pc = 0x802955F0;
                }
            }
            0x802955F0 => {
                cyc += 25;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[25] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[13] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[14] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295678; return;
                } else {
                    cur_pc = 0x80295654;
                }
            }
            0x80295654 => {
                cyc += 9;
                n.r[15] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[9] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802956AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80295678; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295678(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295678 => {
                cyc += 14;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                cur_pc = 0x802956AC;
            }
            0x802956AC => {
                cyc += 20;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.fpu_mtc1(4, n.r[8] as u32);
                n.fpu_mtc1(8, n.r[13] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.fpu_w(32, 10, 8);
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(3, 16, 6, 10);
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.cycles = cyc; n.pc = 0x802956F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802956f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802956F8 => {
                cyc += 14;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[15] as u32);
                n.fpu_w(32, 10, 6);
                n.r[13] = 0xFFFFFFFF803A0000u64;
                cur_pc = 0x8029572C;
            }
            0x8029572C => {
                cyc += 20;
                n.fpu_w(32, 4, 18);
                n.fpu_s(2, 8, 4, 16);
                n.fpu_s(0, 18, 10, 8);
                n.fpu_s(13, 4, 18, 0);
                n.r[10] = n.fpu_mfc1(4);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80295778; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295778(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295778 => {
                cyc += 14;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_mtc1(18, n.r[11] as u32);
                n.r[12] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[12] as u32);
                n.fpu_w(32, 4, 18);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 16);
                n.fpu_s(2, 8, 6, 10);
                n.fpu_s(0, 16, 4, 8);
                cur_pc = 0x802957AC;
            }
            0x802957AC => {
                cyc += 20;
                n.fpu_s(13, 6, 16, 0);
                n.r[8] = n.fpu_mfc1(6);
                n.w32(n.r[14] as u32, n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_mtc1(16, n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802957F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802957f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802957F8 => {
                cyc += 14;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[13] as u32);
                n.fpu_w(32, 6, 16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 10);
                n.fpu_s(2, 8, 18, 4);
                n.fpu_s(0, 10, 6, 8);
                n.fpu_s(13, 18, 10, 0);
                n.r[10] = n.fpu_mfc1(18);
                cur_pc = 0x8029582C;
            }
            0x8029582C => {
                cyc += 16;
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[12] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[24] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029586Cu64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80295924; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029586c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029586C => {
                cyc += 20;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w16(n.r[10] as u32, n.r[2] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[14] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802958BCu64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80295924; return;
            }
            0x802958BC => {
                cyc += 20;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.w16(n.r[24] as u32, n.r[2] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3588)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[12] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[9] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029590Cu64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80295924; return;
            }
            0x8029590C => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w16(n.r[14] as u32, n.r[2] as u16);
                n.cycles = cyc; n.pc = 0x80295914; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295914(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295914 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80295924 => {
                cyc += 5;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as i32) >> 16) as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 16) as i64 as u64;
                cur_pc = 0x80295934;
            }
            0x80295934 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[5] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6), n.r[14] as u16);
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[6] as u32);
                n.r[1] = if (n.r[15] as i64) < (-2048i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[15] as i64) < (2049i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80295968;
                } else {
                    cur_pc = 0x80295954;
                }
            }
            0x80295954 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80295974;
                } else {
                    cur_pc = 0x8029595C;
                }
            }
            0x8029595C => {
                cyc += 3;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6), n.r[24] as u16);
                if b_taken {
                    cur_pc = 0x80295974;
                } else {
                    cur_pc = 0x80295968;
                }
            }
            0x80295968 => {
                cyc += 4;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6), n.r[8] as u16);
                cur_pc = 0x80295974;
            }
            0x80295974 => {
                cyc += 17;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_mtc1(16, n.r[4] as u32);
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_w(32, 18, 16);
                n.fpu_w(32, 8, 6);
                n.fpu_mtc1(9, 0u32);
                n.fpu_s(2, 10, 4, 8);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(0, 6, 10, 18);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_s(33, 4, 6, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(60, 0, 4, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802959C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802959B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802959b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802959B8 => {
                cyc += 5;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x3240));
                n.fpu_d(0, 10, 4, 16);
                n.fpu_d(32, 18, 10, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                cur_pc = 0x802959C8;
            }
            0x802959C8 => {
                cyc += 8;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x3238));
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(60, 0, 4, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802959F8;
                } else {
                    cur_pc = 0x802959E8;
                }
            }
            0x802959E8 => {
                cyc += 5;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x3230));
                n.fpu_d(1, 10, 8, 16);
                n.fpu_d(32, 18, 10, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                cur_pc = 0x802959F8;
            }
            0x802959F8 => {
                cyc += 10;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_s(13, 4, 6, 0);
                n.r[2] = n.fpu_mfc1(4);
                n.r[11] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[2] = n.r[11];
                n.r[12] = ((n.r[2] as i32) >> 16) as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[12];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80295A20 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x3578)) as i32 as i64 as u64;
                cur_pc = 0x80295A28;
            }
            0x80295A28 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < n.r[4] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295AD8; return;
                } else {
                    cur_pc = 0x80295A38;
                }
            }
            0x80295A38 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x3574)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295A58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80295A48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295a48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295A48 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3583), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x80295A60;
                } else {
                    cur_pc = 0x80295A58;
                }
            }
            0x80295A58 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3583), 0u64 as u8);
                cur_pc = 0x80295A60;
            }
            0x80295A60 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFCA68)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[8] as u32);
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[9] as u32);
                cur_pc = 0x80295A7C;
            }
            0x80295A7C => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0x10000u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, n.r[13] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80295A7C; return; }
                    cur_pc = 0x80295A7C;
                } else {
                    cur_pc = 0x80295AB0;
                }
            }
            0x80295AB0 => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D4)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFCA70)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3584), n.r[25] as u8);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x3578), n.r[4] as u32);
                cur_pc = 0x80295AD8;
            }
            0x80295AD8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295ae0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295AE0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                let b_taken = n.r[14] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295C5C; return;
                } else {
                    cur_pc = 0x80295B04;
                }
            }
            0x80295B04 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFB9u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) >> 24) as i32 as i64 as u64;
                n.r[16] = ((n.r[8] as u32) << 24) as i32 as i64 as u64;
                n.r[9] = ((n.r[16] as i32) >> 24) as i64 as u64;
                n.r[16] = n.r[9];
                let b_taken = n.r[16] == n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x3F), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x80295B68;
                } else {
                    cur_pc = 0x80295B28;
                }
            }
            0x80295B28 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295C40; return;
                } else {
                    cur_pc = 0x80295B34;
                }
            }
            0x80295B34 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFC110000u64;
                n.r[12] = n.r[12] | 0x9623u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFF2F0000u64;
                n.r[14] = n.r[14] | 0xFFFFu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295C4C; return;
                } else {
                    cur_pc = 0x80295B68;
                }
            }
            0x80295B68 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) >> 8) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0xFFFFu64;
                let b_taken = n.r[9] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295C30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80295B84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295b84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295B84 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x37), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                cur_pc = 0x80295B94;
            }
            0x80295B94 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0xEE4)) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[14];
                if b_taken {
                    cur_pc = 0x80295BC0;
                } else {
                    cur_pc = 0x80295BB4;
                }
            }
            0x80295BB4 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x80295BCC;
                } else {
                    cur_pc = 0x80295BC0;
                }
            }
            0x80295BC0 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                cur_pc = 0x80295BCC;
            }
            0x80295BCC => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80295BE8;
                } else {
                    cur_pc = 0x80295BD8;
                }
            }
            0x80295BD8 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80295B94; return; }
                    cur_pc = 0x80295B94;
                } else {
                    cur_pc = 0x80295BE8;
                }
            }
            0x80295BE8 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295C14; return;
                } else {
                    cur_pc = 0x80295BF4;
                }
            }
            0x80295BF4 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFCDB0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFCDA8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCD7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80295C14u64;
                n.r[7] = 0x152u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295c14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295C14 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0xEE0)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                cur_pc = 0x80295C30;
            }
            0x80295C30 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80295C4C;
                } else {
                    cur_pc = 0x80295C40;
                }
            }
            0x80295C40 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[9] as u32);
                cur_pc = 0x80295C4C;
            }
            0x80295C4C => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295B04; return;
                } else {
                    cur_pc = 0x80295C5C;
                }
            }
            0x80295C5C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80295C70 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.cycles = cyc; n.pc = 0x80295C88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295c88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295C88 => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFF150)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x28)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                let b_taken = n.r[8] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295E28; return;
                } else {
                    cur_pc = 0x80295CBC;
                }
            }
            0x80295CBC => {
                cyc += 13;
                n.r[10] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[25] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[11] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[12] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.r[13] = n.r32((n.r[25] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80295CF0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802AC4C4; return;
            }
            0x80295CF0 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295D58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80295CF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295cf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295CF8 => {
                cyc += 22;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFF150)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80295D50u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x802AC4C4; return;
            }
            0x80295D50 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295E28; return;
                } else {
                    cur_pc = 0x80295D58;
                }
            }
            0x80295D58 => {
                cyc += 14;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0xE90)) as i8 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295E10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80295D90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295d90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295D90 => {
                cyc += 32;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0xE90)) as i8 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0xE90)) as i8 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x30A8), n.r[8] as u16);
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80295D90; return; }
                    cur_pc = 0x80295D90;
                } else {
                    cur_pc = 0x80295E10;
                }
            }
            0x80295E10 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[10] = 0xFFFFu64;
                n.r[12] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x30A8), n.r[10] as u16);
                cur_pc = 0x80295E28;
            }
            0x80295E28 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80295C88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80295E38; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295e38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295E38 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80295E50 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                cur_pc = 0x80295E5C;
            }
            0x80295E5C => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3570), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x3200)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x356C), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[8] = 0x6B0000u64;
                n.r[9] = 0x6B0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3568), n.r[24] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8DA0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF9F10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x180)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3564), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[4] = n.r[9];
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[7] = 0xAu64;
                n.r[31] = 0xFFFFFFFF80295EC4u64;
                n.r[5] = n.r[14];
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295ec4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295EC4 => {
                cyc += 14;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3560), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x355E), n.r[24] as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295efc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295EFC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBB000000u64;
                n.r[24] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x1301u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80295F7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295f7c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295F7C => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB9000000u64;
                n.r[24] = n.r[24] | 0x31Du64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[25] = 0x400000u64;
                n.r[25] = n.r[25] | 0x4240u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFCFF0000u64;
                n.r[11] = n.r[11] | 0x97FFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x104), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFF2D0000u64;
                n.r[13] = n.r[13] | 0xFEFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFA000000u64;
                n.cycles = cyc; n.pc = 0x80295FFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80295ffc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80295FFC => {
                cyc += 17;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x133)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[10] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80296048; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80296040; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

