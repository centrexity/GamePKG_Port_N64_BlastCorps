// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8025305C {
            if v_pc < 0x802527E4 {
                if v_pc < 0x802523DC {
                    if v_pc < 0x80252180 {
                        if v_pc >= 0x80252044 && v_pc <= 0x802520B8 { f_80252044(n); }
                        else                         if v_pc >= 0x802520CC && v_pc <= 0x802520CC { f_802520cc(n); }
                        else                         if v_pc >= 0x80252100 && v_pc <= 0x80252100 { f_80252100(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80252180 && v_pc <= 0x80252210 { f_80252180(n); }
                        else                         if v_pc >= 0x80252220 && v_pc <= 0x80252278 { f_80252220(n); }
                        else                         if v_pc >= 0x802522AC && v_pc <= 0x802522AC { f_802522ac(n); }
                        else                         if v_pc >= 0x8025232C && v_pc <= 0x8025237C { f_8025232c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802525A8 {
                        if v_pc >= 0x802523DC && v_pc <= 0x802523DC { f_802523dc(n); }
                        else                         if v_pc >= 0x8025245C && v_pc <= 0x802524F8 { f_8025245c(n); }
                        else                         if v_pc >= 0x80252508 && v_pc <= 0x80252564 { f_80252508(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802525A8 && v_pc <= 0x802525F0 { f_802525a8(n); }
                        else                         if v_pc >= 0x8025264C && v_pc <= 0x802526B8 { f_8025264c(n); }
                        else                         if v_pc >= 0x802526FC && v_pc <= 0x80252758 { f_802526fc(n); }
                        else                         if v_pc >= 0x80252770 && v_pc <= 0x802527B0 { f_80252770(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80252C60 {
                    if v_pc < 0x802529D4 {
                        if v_pc >= 0x802527E4 && v_pc <= 0x80252864 { f_802527e4(n); }
                        else                         if v_pc >= 0x80252878 && v_pc <= 0x802528C4 { f_80252878(n); }
                        else                         if v_pc >= 0x80252920 && v_pc <= 0x802529C0 { f_80252920(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802529D4 && v_pc <= 0x80252A18 { f_802529d4(n); }
                        else                         if v_pc >= 0x80252A7C && v_pc <= 0x80252B10 { f_80252a7c(n); }
                        else                         if v_pc >= 0x80252B28 && v_pc <= 0x80252B98 { f_80252b28(n); }
                        else                         if v_pc >= 0x80252BB0 && v_pc <= 0x80252C3C { f_80252bb0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80252E1C {
                        if v_pc >= 0x80252C60 && v_pc <= 0x80252CE4 { f_80252c60(n); }
                        else                         if v_pc >= 0x80252CF4 && v_pc <= 0x80252D74 { f_80252cf4(n); }
                        else                         if v_pc >= 0x80252D84 && v_pc <= 0x80252E04 { f_80252d84(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80252E1C && v_pc <= 0x80252EA8 { f_80252e1c(n); }
                        else                         if v_pc >= 0x80252EC4 && v_pc <= 0x80252F48 { f_80252ec4(n); }
                        else                         if v_pc >= 0x80252F64 && v_pc <= 0x80252FB0 { f_80252f64(n); }
                        else                         if v_pc >= 0x80252FB8 && v_pc <= 0x80252FE8 { f_80252fb8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802537F8 {
                if v_pc < 0x8025342C {
                    if v_pc < 0x80253200 {
                        if v_pc >= 0x8025305C && v_pc <= 0x802530DC { f_8025305c(n); }
                        else                         if v_pc >= 0x802530EC && v_pc <= 0x802530EC { f_802530ec(n); }
                        else                         if v_pc >= 0x80253170 && v_pc <= 0x802531F0 { f_80253170(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80253200 && v_pc <= 0x80253200 { f_80253200(n); }
                        else                         if v_pc >= 0x80253274 && v_pc <= 0x802532F4 { f_80253274(n); }
                        else                         if v_pc >= 0x80253304 && v_pc <= 0x80253388 { f_80253304(n); }
                        else                         if v_pc >= 0x80253398 && v_pc <= 0x8025341C { f_80253398(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80253598 {
                        if v_pc >= 0x8025342C && v_pc <= 0x8025349C { f_8025342c(n); }
                        else                         if v_pc >= 0x802534AC && v_pc <= 0x802534F8 { f_802534ac(n); }
                        else                         if v_pc >= 0x80253508 && v_pc <= 0x80253588 { f_80253508(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80253598 && v_pc <= 0x80253618 { f_80253598(n); }
                        else                         if v_pc >= 0x80253638 && v_pc <= 0x802536C0 { f_80253638(n); }
                        else                         if v_pc >= 0x802536D0 && v_pc <= 0x8025375C { f_802536d0(n); }
                        else                         if v_pc >= 0x8025376C && v_pc <= 0x802537C4 { f_8025376c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80253BBC {
                    if v_pc < 0x80253964 {
                        if v_pc >= 0x802537F8 && v_pc <= 0x80253878 { f_802537f8(n); }
                        else                         if v_pc >= 0x8025388C && v_pc <= 0x8025390C { f_8025388c(n); }
                        else                         if v_pc >= 0x80253930 && v_pc <= 0x80253950 { f_80253930(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80253964 && v_pc <= 0x802539E4 { f_80253964(n); }
                        else                         if v_pc >= 0x80253A00 && v_pc <= 0x80253A68 { f_80253a00(n); }
                        else                         if v_pc >= 0x80253A78 && v_pc <= 0x80253B14 { f_80253a78(n); }
                        else                         if v_pc >= 0x80253B28 && v_pc <= 0x80253B54 { f_80253b28(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80253DDC {
                        if v_pc >= 0x80253BBC && v_pc <= 0x80253C10 { f_80253bbc(n); }
                        else                         if v_pc >= 0x80253C20 && v_pc <= 0x80253C20 { f_80253c20(n); }
                        else                         if v_pc >= 0x80253CA0 && v_pc <= 0x80253D34 { f_80253ca0(n); }
                        else                         if v_pc >= 0x80253D44 && v_pc <= 0x80253DD0 { f_80253d44(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80253DDC && v_pc <= 0x80253E74 { f_80253ddc(n); }
                        else                         if v_pc >= 0x80253E84 && v_pc <= 0x80253EFC { f_80253e84(n); }
                        else                         if v_pc >= 0x80253F10 && v_pc <= 0x80253FA4 { f_80253f10(n); }
                        else                         if v_pc >= 0x80253FA8 && v_pc <= 0x80253FA8 { f_80253fa8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80252044 || nxt > 0x80253FA8 { return; }
    }
}

pub fn f_80252044(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252044 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80252054;
                }
            }
            0x80252054 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80252064;
                }
            }
            0x80252064 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4412)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802520B8;
                } else {
                    cur_pc = 0x80252074;
                }
            }
            0x80252074 => {
                cyc += 17;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x443E)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x509C)) as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[15] = n.lo;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802520CC; return;
                } else {
                    cur_pc = 0x802520B8;
                }
            }
            0x802520B8 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x802520CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802520cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802520CC => {
                cyc += 13;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x76B8));
                n.fpu_w(32, 10, 16);
                n.fpu_s(3, 4, 10, 8);
                n.fpu_s(33, 18, 4, 0);
                n.fpu_d(2, 16, 18, 6);
                n.r[31] = 0xFFFFFFFF80252100u64;
                n.fpu_d(32, 12, 16, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252100(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252100 => {
                cyc += 33;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x444C)) as i16 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_mtc1(10, n.r[11] as u32);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 10);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[12] as u32);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.fpu_w(32, 10, 16);
                n.fpu_s(2, 18, 8, 4);
                n.fpu_mtc1(4, n.r[13] as u32);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x444E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(2, 6, 0, 18);
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.fpu_w(32, 18, 4);
                n.fpu_s(1, 8, 10, 6);
                n.fpu_mtc1(6, n.r[11] as u32);
                n.fpu_s(0, 16, 8, 18);
                n.fpu_w(32, 4, 6);
                n.fpu_s(13, 10, 16, 0);
                n.r[15] = n.fpu_mfc1(10);
                n.r[24] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80252180; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252180(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252180 => {
                cyc += 12;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[10] as u32);
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x76B0));
                n.fpu_s(3, 18, 4, 8);
                n.fpu_s(33, 16, 18, 0);
                n.fpu_d(2, 6, 16, 10);
                n.r[31] = 0xFFFFFFFF802521B0u64;
                n.fpu_d(32, 12, 6, 0);
                n.cycles = cyc; n.pc = 0x80257514; return;
            }
            0x802521B0 => {
                cyc += 24;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x444C)) as i16 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[12] as u32);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 4);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 4, 6);
                n.fpu_s(2, 16, 8, 18);
                n.fpu_mtc1(18, n.r[14] as u32);
                n.fpu_s(2, 10, 0, 16);
                n.fpu_w(32, 16, 18);
                n.fpu_s(1, 8, 4, 10);
                n.fpu_s(0, 6, 8, 16);
                n.fpu_s(13, 4, 6, 0);
                n.r[24] = n.fpu_mfc1(4);
                n.r[25] = ((n.r[24] as u32) << 11) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80252210;
                }
            }
            0x80252210 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4412)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252264; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252220; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252220(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252220 => {
                cyc += 17;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x443E)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x509C)) as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[15] = n.lo;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x80252278;
                } else {
                    cur_pc = 0x80252264;
                }
            }
            0x80252264 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[9] as u16);
                cur_pc = 0x80252278;
            }
            0x80252278 => {
                cyc += 13;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(10, n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x76A8));
                n.fpu_w(32, 18, 10);
                n.fpu_s(3, 16, 18, 8);
                n.fpu_s(33, 6, 16, 0);
                n.fpu_d(2, 10, 6, 4);
                n.r[31] = 0xFFFFFFFF802522ACu64;
                n.fpu_d(32, 12, 10, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802522ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802522AC => {
                cyc += 33;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x444C)) as i16 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[11] as u32);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[12] as u32);
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0xC2D)) as i8 as i64 as u64;
                n.fpu_w(32, 18, 10);
                n.fpu_s(2, 6, 8, 16);
                n.fpu_mtc1(16, n.r[13] as u32);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(2, 4, 0, 6);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x444E)) as i16 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_s(0, 8, 4, 18);
                n.cycles = cyc; n.pc = 0x8025232C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025232c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025232C => {
                cyc += 20;
                n.fpu_mtc1(18, n.r[14] as u32);
                n.r[13] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.fpu_s(0, 10, 8, 6);
                n.fpu_w(32, 16, 18);
                n.fpu_s(13, 4, 10, 0);
                n.r[15] = n.fpu_mfc1(4);
                n.r[24] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[13] as u32);
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x76A0));
                n.fpu_s(3, 6, 16, 8);
                n.fpu_s(33, 10, 6, 0);
                n.fpu_d(2, 18, 10, 4);
                n.r[31] = 0xFFFFFFFF8025237Cu64;
                n.fpu_d(32, 12, 18, 0);
                n.cycles = cyc; n.pc = 0x80257514; return;
            }
            0x8025237C => {
                cyc += 24;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x444C)) as i16 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[15] as u32);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 16, 18);
                n.fpu_s(2, 10, 8, 6);
                n.fpu_mtc1(6, n.r[25] as u32);
                n.fpu_s(2, 4, 0, 10);
                n.fpu_w(32, 10, 6);
                n.fpu_s(0, 8, 4, 16);
                n.fpu_s(0, 18, 8, 10);
                n.fpu_s(13, 4, 18, 0);
                n.r[10] = n.fpu_mfc1(4);
                n.r[9] = ((n.r[10] as u32) << 11) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802523DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802523dc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802523DC => {
                cyc += 33;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x1584)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBBB0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16(n.r[15] as u32) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[14] as u32);
                n.r[24] = n.r16(n.r[15] as u32) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x7D0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[13] as u32);
                n.r[14] = n.r16(n.r[15] as u32) as u64;
                n.cycles = cyc; n.pc = 0x8025245C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025245c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025245C => {
                cyc += 12;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x8025248C;
                }
            }
            0x8025248C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802524F8;
                } else {
                    cur_pc = 0x8025249C;
                }
            }
            0x8025249C => {
                cyc += 23;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFE890)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[8] as u32);
                n.r[9] = ((n.r[10] as u32).wrapping_add(0xD48)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[12] as u32);
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x1770)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x802524F8;
                }
            }
            0x802524F8 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252564; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252508; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252508(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252508 => {
                cyc += 23;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x3E80)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[13] as u32);
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x3A98)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[11] as u32);
                n.r[10] = ((n.r[8] as u32).wrapping_add(0xFFFFF448)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80252564;
                }
            }
            0x80252564 => {
                cyc += 17;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0xFA0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[11] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x960)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802525BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802525A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802525a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802525A8 => {
                cyc += 6;
                n.r[1] = 0x5D0000u64;
                n.r[1] = n.r[1] | 0xC000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[9] as u32);
                cur_pc = 0x802525BC;
            }
            0x802525BC => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0xFFFFF060)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 11) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x802525E0;
                }
            }
            0x802525E0 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025264C; return;
                } else {
                    cur_pc = 0x802525F0;
                }
            }
            0x802525F0 => {
                cyc += 23;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1770)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[12] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_add(0xD48)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[14] as u32);
                n.r[10] = ((n.r[25] as u32).wrapping_add(0xFFFFE890)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025264C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025264c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025264C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802526B8;
                } else {
                    cur_pc = 0x8025265C;
                }
            }
            0x8025265C => {
                cyc += 23;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0xFFFFC180)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[11] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x3A98)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[10] as u32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xBB8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x802526B8;
                }
            }
            0x802526B8 => {
                cyc += 17;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFF060)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[10] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x960)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = n.r[13] != 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252710; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802526FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802526fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802526FC => {
                cyc += 6;
                n.r[1] = 0x5D0000u64;
                n.r[1] = n.r[1] | 0xC000u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[15] as u32);
                cur_pc = 0x80252710;
            }
            0x80252710 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFA0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 11) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80252734;
                }
            }
            0x80252734 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802528C4; return;
                } else {
                    cur_pc = 0x80252744;
                }
            }
            0x80252744 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252770; return;
                } else {
                    cur_pc = 0x80252758;
                }
            }
            0x80252758 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x3298)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802527B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252770; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252770(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252770 => {
                cyc += 17;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x3298)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x509C)) as u64;
                n.r[14] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as i32) >> 16) as i64 as u64;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[8] = n.lo;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[13] as u16);
                cur_pc = 0x802527B0;
            }
            0x802527B0 => {
                cyc += 13;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7698));
                n.fpu_w(32, 6, 16);
                n.fpu_s(3, 10, 6, 8);
                n.fpu_s(33, 18, 10, 0);
                n.fpu_d(2, 16, 18, 4);
                n.r[31] = 0xFFFFFFFF802527E4u64;
                n.fpu_d(32, 12, 16, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802527e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802527E4 => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[1] = 0x45FA0000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 0, 10);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(16, n.r[14] as u32);
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0xDAC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 11) as i32 as i64 as u64;
                n.fpu_w(32, 6, 16);
                n.fpu_s(1, 4, 8, 18);
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_s(0, 10, 4, 6);
                n.fpu_w(32, 16, 18);
                n.fpu_s(13, 8, 10, 0);
                n.r[24] = n.fpu_mfc1(8);
                n.r[25] = ((n.r[24] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[9] as u32);
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x7690));
                cur_pc = 0x80252864;
            }
            0x80252864 => {
                cyc += 5;
                n.fpu_s(3, 6, 16, 4);
                n.fpu_s(33, 10, 6, 0);
                n.fpu_d(2, 18, 10, 8);
                n.r[31] = 0xFFFFFFFF80252878u64;
                n.fpu_d(32, 12, 18, 0);
                n.cycles = cyc; n.pc = 0x80257514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252878(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252878 => {
                cyc += 19;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.r[1] = 0x45FA0000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 0, 6);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(18, n.r[15] as u32);
                n.fpu_w(32, 4, 16);
                n.fpu_w(32, 16, 18);
                n.fpu_s(1, 8, 4, 10);
                n.fpu_s(0, 6, 8, 16);
                n.fpu_s(13, 4, 6, 0);
                n.r[11] = n.fpu_mfc1(4);
                n.r[24] = ((n.r[11] as u32) << 11) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x802528C4;
                }
            }
            0x802528C4 => {
                cyc += 23;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFE0C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[13] as u32);
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x1770)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[14] as u32);
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x1F4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252920; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252920(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252920 => {
                cyc += 23;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0xFFFFF060)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[14] as u32);
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x1388)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[25] as u32);
                n.r[13] = ((n.r[9] as u32).wrapping_add(0xFA0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x8025297C;
                }
            }
            0x8025297C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4410)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802529C0;
                } else {
                    cur_pc = 0x8025298C;
                }
            }
            0x8025298C => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4404)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4408)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x440C)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x802529C0;
                }
            }
            0x802529C0 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x40u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802529F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802529D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802529d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802529D4 => {
                cyc += 10;
                n.r[10] = 0x2328u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x444C), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x2AF8u64;
                n.w16((n.r[1] as u32).wrapping_add(0x444E), n.r[8] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x2AF8u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4420), n.r[9] as u32);
                cur_pc = 0x802529F8;
            }
            0x802529F8 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252A7C; return;
                } else {
                    cur_pc = 0x80252A08;
                }
            }
            0x80252A08 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x4750)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252A7C; return;
                } else {
                    cur_pc = 0x80252A18;
                }
            }
            0x80252A18 => {
                cyc += 25;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x474C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x4748)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4744)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[24] as u32);
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[9] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252A7C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252a7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252A7C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80252B00;
                } else {
                    cur_pc = 0x80252A8C;
                }
            }
            0x80252A8C => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x4750)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80252B00;
                } else {
                    cur_pc = 0x80252A9C;
                }
            }
            0x80252A9C => {
                cyc += 25;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x474C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4748)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x4744)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[9] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[14] as u32);
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80252B00;
                }
            }
            0x80252B00 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x998)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252B88; return;
                } else {
                    cur_pc = 0x80252B10;
                }
            }
            0x80252B10 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4414)) as i32 as i64 as u64;
                n.r[4] = 0x9C4u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80252B28u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80255034; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252b28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252B28 => {
                cyc += 24;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x767C)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x767E)) as i16 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x7680)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[14] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1388)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[10] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80252B88;
                }
            }
            0x80252B88 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x996)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252C04; return;
                } else {
                    cur_pc = 0x80252B98;
                }
            }
            0x80252B98 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4414)) as i32 as i64 as u64;
                n.r[4] = 0x9C4u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80252BB0u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80255034; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252bb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252BB0 => {
                cyc += 21;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7670)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7674)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7678)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[10] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1388)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[13] as u32);
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80252C04;
                }
            }
            0x80252C04 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x997)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252CE4; return;
                } else {
                    cur_pc = 0x80252C14;
                }
            }
            0x80252C14 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x386C)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80252C24;
                }
            }
            0x80252C24 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4414)) as i32 as i64 as u64;
                n.r[4] = 0x9C4u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80252C3Cu64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80255034; return;
            }
            0x80252C3C => {
                cyc += 9;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x386C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[10] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[9] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 11) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[12] = ((n.r[13] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252C68; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252C60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252c60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252C60 => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80252C68;
            }
            0x80252C68 => {
                cyc += 9;
                n.r[15] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[24] as u32);
                n.r[8] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[10] as u32).wrapping_add(0x14)) as i16 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[13] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80252C94;
                } else {
                    cur_pc = 0x80252C8C;
                }
            }
            0x80252C8C => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80252C94;
            }
            0x80252C94 => {
                cyc += 12;
                n.r[1] = 0x9C0000u64;
                n.r[1] = n.r[1] | 0x4000u64;
                n.r[12] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[14] as u32);
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[10] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[25] = ((n.r[24] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80252CCC;
                } else {
                    cur_pc = 0x80252CC4;
                }
            }
            0x80252CC4 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80252CCC;
            }
            0x80252CCC => {
                cyc += 6;
                n.r[8] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F48; return;
                } else {
                    cur_pc = 0x80252CE4;
                }
            }
            0x80252CE4 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4A85)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252E5C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252CF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252cf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252CF4 => {
                cyc += 11;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x443E)) as i16 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[11] = ((n.r[15] as i32) >> 12) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80252D28;
                } else {
                    cur_pc = 0x80252D20;
                }
            }
            0x80252D20 => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 12) as i64 as u64;
                cur_pc = 0x80252D28;
            }
            0x80252D28 => {
                cyc += 15;
                n.fpu_mtc1(10, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x4414));
                n.fpu_w(32, 18, 10);
                n.r[1] = 0x43340000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(1, 16, 18, 8);
                n.fpu_s(0, 4, 16, 6);
                n.fpu_s(13, 10, 4, 0);
                n.r[25] = n.fpu_mfc1(10);
                n.r[9] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.w16((n.r[29] as u32).wrapping_add(0x76), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x80252D74;
                } else {
                    cur_pc = 0x80252D64;
                }
            }
            0x80252D64 => {
                cyc += 5;
                n.r[13] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x76), n.r[14] as u16);
                cur_pc = 0x80252D74;
            }
            0x80252D74 => {
                cyc += 4;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (360i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x168u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252D94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252D84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252d84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252D84 => {
                cyc += 5;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[15] = n.hi;
                n.w16((n.r[29] as u32).wrapping_add(0x76), n.r[15] as u16);
                cur_pc = 0x80252D94;
            }
            0x80252D94 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    cur_pc = 0x80252DB0;
                } else {
                    cur_pc = 0x80252DA8;
                }
            }
            0x80252DA8 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x80252DE0;
                } else {
                    cur_pc = 0x80252DB0;
                }
            }
            0x80252DB0 => {
                cyc += 10;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_add(0x444C)) as i16 as i64 as u64;
                n.fpu_mtc1(18, n.r[24] as u32);
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 18);
                n.r[5] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF80252DD8u64;
                n.cycles = cyc; n.pc = 0x80255034; return;
            }
            0x80252DD8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252E1C; return;
                } else {
                    cur_pc = 0x80252DE0;
                }
            }
            0x80252DE0 => {
                cyc += 7;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_add(0x444C)) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[8] as u32);
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                n.r[9] = ((n.r[4] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80252E04;
                } else {
                    cur_pc = 0x80252DFC;
                }
            }
            0x80252DFC => {
                cyc += 3;
                n.r[1] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x80252E04;
            }
            0x80252E04 => {
                cyc += 6;
                n.fpu_w(32, 8, 8);
                n.r[4] = n.r[9];
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF80252E1Cu64;
                n.cycles = cyc; n.pc = 0x80255034; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252e1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252E1C => {
                cyc += 16;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4420)) as i32 as i64 as u64;
                n.r[1] = 0x5u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD8), 0u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F00; return;
                } else {
                    cur_pc = 0x80252E5C;
                }
            }
            0x80252E5C => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4414)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_add(0x444C)) as i16 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80252E78u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80255034; return;
            }
            0x80252E78 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4411)) as u64;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252EE0; return;
                } else {
                    cur_pc = 0x80252E88;
                }
            }
            0x80252E88 => {
                cyc += 8;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7688));
                n.fpu_s(33, 6, 16, 0);
                n.fpu_d(62, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x40610000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252EE0; return;
                } else {
                    cur_pc = 0x80252EA8;
                }
            }
            0x80252EA8 => {
                cyc += 7;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(62, 0, 6, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252EE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252EC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252ec4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252EC4 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x3908)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80252F00;
                } else {
                    cur_pc = 0x80252EE0;
                }
            }
            0x80252EE0 => {
                cyc += 9;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4420)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[14] as u32);
                cur_pc = 0x80252F00;
            }
            0x80252F00 => {
                cyc += 19;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[8] as u32);
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[15] as u32);
                cur_pc = 0x80252F48;
            }
            0x80252F48 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                let b_taken = n.r[24] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252F70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252F64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252f64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252F64 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802531F0; return;
                } else {
                    cur_pc = 0x80252F70;
                }
            }
            0x80252F70 => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x80252F80;
                } else {
                    cur_pc = 0x80252F78;
                }
            }
            0x80252F78 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802532F4; return;
                } else {
                    cur_pc = 0x80252F80;
                }
            }
            0x80252F80 => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x80252F90;
                } else {
                    cur_pc = 0x80252F88;
                }
            }
            0x80252F88 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252FD8; return;
                } else {
                    cur_pc = 0x80252F90;
                }
            }
            0x80252F90 => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x200u64;
                if b_taken {
                    cur_pc = 0x80252FA0;
                } else {
                    cur_pc = 0x80252F98;
                }
            }
            0x80252F98 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802530DC; return;
                } else {
                    cur_pc = 0x80252FA0;
                }
            }
            0x80252FA0 => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    cur_pc = 0x80252FB0;
                } else {
                    cur_pc = 0x80252FA8;
                }
            }
            0x80252FA8 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802530DC; return;
                } else {
                    cur_pc = 0x80252FB0;
                }
            }
            0x80252FB0 => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80252FC0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80252FB8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80252fb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80252FB8 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802531F0; return;
                } else {
                    cur_pc = 0x80252FC0;
                }
            }
            0x80252FC0 => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    cur_pc = 0x80252FD0;
                } else {
                    cur_pc = 0x80252FC8;
                }
            }
            0x80252FC8 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802531F0; return;
                } else {
                    cur_pc = 0x80252FD0;
                }
            }
            0x80252FD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253378; return;
                } else {
                    cur_pc = 0x80252FD8;
                }
            }
            0x80252FD8 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025305C; return;
                } else {
                    cur_pc = 0x80252FE8;
                }
            }
            0x80252FE8 => {
                cyc += 29;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[9] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x7D0)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 8, 16);
                n.fpu_mtc1(16, n.r[12] as u32);
                n.fpu_w(32, 10, 6);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025305C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025305c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025305C => {
                cyc += 32;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[14] as u32);
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 10, 6);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A78)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 8, 16);
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x2AF8)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[11] as u32);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    cur_pc = 0x802530DC;
                }
            }
            0x802530DC => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802530EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802530ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802530EC => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[12] as u32);
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(0x7D0)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 8, 16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 6);
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[25] as u32);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253170; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253170(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253170 => {
                cyc += 32;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[8] as u32);
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 6);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 8, 16);
                n.fpu_mtc1(16, n.r[10] as u32);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    cur_pc = 0x802531F0;
                }
            }
            0x802531F0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253274; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253200; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253200(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253200 => {
                cyc += 29;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[24] as u32);
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x7D0)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[11] as u32);
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 8, 16);
                n.fpu_mtc1(16, n.r[9] as u32);
                n.fpu_w(32, 10, 6);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253274; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253274(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253274 => {
                cyc += 32;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0xD14)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[12] as u32);
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0xCEC)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(6, n.r[14] as u32);
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0xD0C)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 6);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 8, 16);
                n.fpu_mtc1(16, n.r[24] as u32);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    cur_pc = 0x802532F4;
                }
            }
            0x802532F4 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253378; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253304; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253304(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253304 => {
                cyc += 29;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[11] as u32);
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x7D0)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[8] as u32);
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 8, 16);
                n.fpu_mtc1(16, n.r[13] as u32);
                n.fpu_w(32, 10, 6);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    cur_pc = 0x80253378;
                }
            }
            0x80253378 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025340C; return;
                } else {
                    cur_pc = 0x80253388;
                }
            }
            0x80253388 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x4750)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025340C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253398; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253398(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253398 => {
                cyc += 29;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[10] as u32);
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1770)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[24] as u32);
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 8, 16);
                n.fpu_mtc1(16, n.r[25] as u32);
                n.fpu_w(32, 10, 6);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    cur_pc = 0x8025340C;
                }
            }
            0x8025340C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025349C; return;
                } else {
                    cur_pc = 0x8025341C;
                }
            }
            0x8025341C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x4750)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025349C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025342C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025342c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025342C => {
                cyc += 28;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[8] as u32);
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 6);
                n.fpu_s(3, 4, 8, 16);
                n.fpu_mtc1(16, n.r[12] as u32);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    cur_pc = 0x8025349C;
                }
            }
            0x8025349C => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x998)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802534F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802534AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802534ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802534AC => {
                cyc += 19;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x767C)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x767E)) as i16 as i64 as u64;
                n.fpu_mtc1(18, n.r[10] as u32);
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x7680)) as i16 as i64 as u64;
                n.fpu_mtc1(16, n.r[15] as u32);
                n.fpu_w(32, 8, 18);
                n.fpu_mtc1(6, n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 4, 16);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 10, 6);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    cur_pc = 0x802534F8;
                }
            }
            0x802534F8 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x996)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253578; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253508; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253508(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253508 => {
                cyc += 28;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7670)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[11] as u32);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7674)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(6, n.r[9] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7678)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 6);
                n.fpu_s(3, 4, 8, 16);
                n.fpu_mtc1(16, n.r[8] as u32);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 4, 6);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    cur_pc = 0x80253578;
                }
            }
            0x80253578 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x997)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253638; return;
                } else {
                    cur_pc = 0x80253588;
                }
            }
            0x80253588 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x386C)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253598; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253598(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253598 => {
                cyc += 33;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[10] = n.r16(n.r[12] as u32) as i16 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[15] as u32);
                n.fpu_mtc1(4, 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 8, 18);
                n.fpu_s(33, 16, 8, 0);
                n.fpu_d(3, 6, 16, 4);
                n.fpu_mtc1(4, 0u32);
                n.fpu_d(32, 10, 6, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[25] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[12] as u32).wrapping_add(0x14)) as i16 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 8, 18);
                n.fpu_s(33, 16, 8, 0);
                n.fpu_d(3, 6, 16, 4);
                n.fpu_mtc1(4, 0u32);
                n.fpu_d(32, 10, 6, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[8] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[12] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80253618;
            }
            0x80253618 => {
                cyc += 8;
                n.fpu_mtc1(18, n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 8, 18);
                n.fpu_s(33, 16, 8, 0);
                n.fpu_d(3, 6, 16, 4);
                n.fpu_d(32, 10, 6, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802536C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253638; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253638(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253638 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[15] as u32);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.fpu_w(32, 8, 18);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x99C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 8, 16);
                n.fpu_mtc1(6, n.r[11] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 6);
                n.r[8] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[8] as u32);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 4, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x802536B8;
            }
            0x802536B8 => {
                cyc += 3;
                n.fpu_s(3, 10, 4, 6);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5080));
                cur_pc = 0x802536C0;
            }
            0x802536C0 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025373C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802536D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802536d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802536D0 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x31u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025373C;
                } else {
                    cur_pc = 0x802536E4;
                }
            }
            0x802536E4 => {
                cyc += 23;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x3E80)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[11] as u32);
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x3A98)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[8] as u32);
                n.r[15] = ((n.r[10] as u32).wrapping_add(0xFFFFF448)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[24] as u32);
                cur_pc = 0x8025373C;
            }
            0x8025373C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253930; return;
                } else {
                    cur_pc = 0x8025374C;
                }
            }
            0x8025374C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x469B)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253930; return;
                } else {
                    cur_pc = 0x8025375C;
                }
            }
            0x8025375C => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4412)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253784; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025376C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025376c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025376C => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x3298)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[8] as u16);
                if b_taken {
                    cur_pc = 0x802537C4;
                } else {
                    cur_pc = 0x80253784;
                }
            }
            0x80253784 => {
                cyc += 17;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x3298)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x509C)) as u64;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.r[15] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[11] = n.lo;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x509C), n.r[9] as u16);
                cur_pc = 0x802537C4;
            }
            0x802537C4 => {
                cyc += 13;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7680));
                n.fpu_w(32, 8, 18);
                n.fpu_s(3, 4, 8, 16);
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(2, 18, 6, 10);
                n.r[31] = 0xFFFFFFFF802537F8u64;
                n.fpu_d(32, 12, 18, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802537f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802537F8 => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[1] = 0x45FA0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_mtc1(8, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.fpu_s(2, 6, 0, 4);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(18, n.r[14] as u32);
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x509C)) as i16 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0xDAC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 11) as i32 as i64 as u64;
                n.fpu_w(32, 8, 18);
                n.fpu_s(1, 10, 16, 6);
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_s(0, 4, 10, 8);
                n.fpu_w(32, 18, 6);
                n.fpu_s(13, 16, 4, 0);
                n.r[15] = n.fpu_mfc1(16);
                n.r[24] = ((n.r[15] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[12] as u32);
                n.r[1] = 0x46800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x7678));
                cur_pc = 0x80253878;
            }
            0x80253878 => {
                cyc += 5;
                n.fpu_s(3, 8, 18, 10);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_d(2, 6, 4, 16);
                n.r[31] = 0xFFFFFFFF8025388Cu64;
                n.fpu_d(32, 12, 6, 0);
                n.cycles = cyc; n.pc = 0x80257514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025388c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025388C => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x32B0)) as i32 as i64 as u64;
                n.r[1] = 0x45FA0000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(18, n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 0, 8);
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.fpu_mtc1(6, n.r[13] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x32B8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.fpu_w(32, 10, 18);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x32B4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x7D0)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 6);
                n.fpu_mtc1(6, n.r[24] as u32);
                n.fpu_s(1, 16, 10, 4);
                n.fpu_s(0, 8, 16, 18);
                n.fpu_w(32, 16, 6);
                n.fpu_s(13, 4, 8, 0);
                n.r[10] = n.fpu_mfc1(4);
                n.fpu_mtc1(4, n.r[11] as u32);
                n.r[15] = ((n.r[10] as u32) << 11) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[15] as u32);
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_w(32, 6, 4);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 8, 16, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                cur_pc = 0x8025390C;
            }
            0x8025390C => {
                cyc += 10;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 18, 6, 16);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 4, 10, 8);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5080));
                n.cycles = cyc; n.pc = 0x80253930; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253930(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253930 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253A00; return;
                } else {
                    cur_pc = 0x80253948;
                }
            }
            0x80253948 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253A00; return;
                } else {
                    cur_pc = 0x80253950;
                }
            }
            0x80253950 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x3Bu64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253964; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253964(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253964 => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x1900)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(6, n.r[8] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[10] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x3070)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[25] as u32);
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFE700)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 6);
                n.r[13] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[13] as u32);
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(8, n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 10, 16, 18);
                n.fpu_mtc1(18, n.r[11] as u32);
                n.fpu_w(32, 4, 8);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_w(32, 10, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x802539E4;
            }
            0x802539E4 => {
                cyc += 8;
                n.fpu_s(3, 16, 4, 6);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(3, 4, 10, 8);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x5080));
                n.cycles = cyc; n.pc = 0x80253A00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253a00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253A00 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x20000000u64;
                n.r[10] = n.r[14] & n.r[1];
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x2104u64;
                if b_taken {
                    cur_pc = 0x80253A28;
                } else {
                    cur_pc = 0x80253A20;
                }
            }
            0x80253A20 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253C10; return;
                } else {
                    cur_pc = 0x80253A28;
                }
            }
            0x80253A28 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x4750)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253C10; return;
                } else {
                    cur_pc = 0x80253A38;
                }
            }
            0x80253A38 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x95)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253C10; return;
                } else {
                    cur_pc = 0x80253A44;
                }
            }
            0x80253A44 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x80253A54;
                } else {
                    cur_pc = 0x80253A4C;
                }
            }
            0x80253A4C => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253C10; return;
                } else {
                    cur_pc = 0x80253A54;
                }
            }
            0x80253A54 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x23u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253C10; return;
                } else {
                    cur_pc = 0x80253A68;
                }
            }
            0x80253A68 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4A85)) as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253C10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253A78; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253a78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253A78 => {
                cyc += 28;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 16, 6, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(2, 10, 16, 18);
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 16, 4, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5080));
                n.fpu_d(13, 8, 10, 0);
                n.fpu_d(2, 10, 16, 18);
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 16, 4, 0);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x70));
                n.r[1] = 0x10u64;
                n.fpu_d(13, 8, 10, 0);
                n.fpu_d(2, 10, 16, 18);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_d(13, 8, 10, 0);
                let b_taken = n.r[25] != n.r[1];
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x68));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253B54; return;
                } else {
                    cur_pc = 0x80253AE8;
                }
            }
            0x80253AE8 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x7670));
                n.fpu_s(60, 0, 16, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253B54; return;
                } else {
                    cur_pc = 0x80253B00;
                }
            }
            0x80253B00 => {
                cyc += 5;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x766C));
                n.fpu_s(60, 0, 6, 18);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253B54; return;
                } else {
                    cur_pc = 0x80253B14;
                }
            }
            0x80253B14 => {
                cyc += 5;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x7668));
                n.fpu_s(60, 0, 10, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253B54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253B28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253b28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253B28 => {
                cyc += 5;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x7664));
                n.fpu_s(60, 0, 4, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3FC00000u64;
                if b_taken {
                    cur_pc = 0x80253B54;
                } else {
                    cur_pc = 0x80253B3C;
                }
            }
            0x80253B3C => {
                cyc += 7;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x7420));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x7660));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xF8));
                cur_pc = 0x80253B54;
            }
            0x80253B54 => {
                cyc += 27;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43EC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x7420));
                n.r[24] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[24] as u32);
                n.fpu_mtc1(16, n.r[9] as u32);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 10, 18);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43F0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43F4)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 16);
                n.fpu_s(2, 8, 10, 4);
                n.r[8] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[11] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_s(0, 18, 8, 6);
                n.fpu_w(32, 8, 16);
                n.fpu_s(13, 10, 18, 0);
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_s(2, 6, 8, 4);
                n.cycles = cyc; n.pc = 0x80253BBC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253bbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253BBC => {
                cyc += 7;
                n.r[15] = n.fpu_mfc1(10);
                n.w32((n.r[1] as u32).wrapping_add(0x43EC), n.r[15] as u32);
                n.fpu_w(32, 10, 18);
                n.fpu_mtc1(18, n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x80253BD4;
            }
            0x80253BD4 => {
                cyc += 16;
                n.fpu_s(0, 16, 6, 10);
                n.fpu_w(32, 6, 18);
                n.fpu_s(13, 8, 16, 0);
                n.fpu_mtc1(16, n.r[24] as u32);
                n.fpu_s(2, 10, 6, 4);
                n.r[25] = n.fpu_mfc1(8);
                n.w32((n.r[1] as u32).wrapping_add(0x43F0), n.r[25] as u32);
                n.fpu_w(32, 8, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 18, 10, 8);
                n.fpu_s(13, 6, 18, 0);
                n.r[15] = n.fpu_mfc1(6);
                n.w32((n.r[1] as u32).wrapping_add(0x43F4), n.r[15] as u32);
                cur_pc = 0x80253C10;
            }
            0x80253C10 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4412)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253CEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253C20; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253c20(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253C20 => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43EC)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xFC));
                n.fpu_mtc1(18, n.r[13] as u32);
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[10] as u32);
                n.fpu_w(32, 6, 18);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43F0)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 4);
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43F4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 16, 10);
                n.fpu_mtc1(10, n.r[14] as u32);
                n.r[13] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 18, 10);
                n.fpu_s(0, 4, 8, 6);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xF8));
                n.fpu_s(13, 16, 4, 0);
                n.fpu_mtc1(4, n.r[24] as u32);
                n.fpu_s(2, 6, 18, 8);
                n.fpu_mtc1(8, n.r[13] as u32);
                n.r[11] = n.fpu_mfc1(16);
                n.cycles = cyc; n.pc = 0x80253CA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253ca0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253CA0 => {
                cyc += 19;
                n.w32((n.r[1] as u32).wrapping_add(0x43F8), n.r[11] as u32);
                n.fpu_w(32, 16, 4);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 4, 8);
                n.fpu_s(0, 10, 6, 16);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xF4));
                n.fpu_s(13, 18, 10, 0);
                n.fpu_mtc1(10, n.r[10] as u32);
                n.fpu_s(2, 16, 4, 6);
                n.r[12] = n.fpu_mfc1(18);
                n.w32((n.r[1] as u32).wrapping_add(0x43FC), n.r[12] as u32);
                n.fpu_w(32, 18, 10);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 8, 16, 18);
                n.fpu_s(13, 4, 8, 0);
                n.r[11] = n.fpu_mfc1(4);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4400), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x80253D34;
                } else {
                    cur_pc = 0x80253CEC;
                }
            }
            0x80253CEC => {
                cyc += 19;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43EC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43F0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43F8), n.r[9] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43F4)) as i32 as i64 as u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x509E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x43FC), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4400), n.r[24] as u32);
                n.r[15] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[15];
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x50A0), n.r[16] as u16);
                cur_pc = 0x80253D34;
            }
            0x80253D34 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4424)) as u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253EEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253D44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253d44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253D44 => {
                cyc += 8;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x7658));
                n.fpu_s(33, 10, 6, 0);
                n.fpu_d(60, 0, 10, 16);
                let b_taken = n.fpu_cond();
                n.r[1] = 0x40610000u64;
                if b_taken {
                    cur_pc = 0x80253D80;
                } else {
                    cur_pc = 0x80253D64;
                }
            }
            0x80253D64 => {
                cyc += 7;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(60, 0, 18, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253EEC; return;
                } else {
                    cur_pc = 0x80253D80;
                }
            }
            0x80253D80 => {
                cyc += 13;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[6] as i32) >> 11) as i64 as u64;
                n.r[13] = ((n.r[5] as i32) >> 11) as i64 as u64;
                n.r[8] = ((n.r[4] as i32) >> 11) as i64 as u64;
                n.r[4] = n.r[8];
                n.r[5] = n.r[13];
                n.r[31] = 0xFFFFFFFF80253DB4u64;
                n.r[6] = n.r[10];
                n.cycles = cyc; n.pc = 0x802CE4F0; return;
            }
            0x80253DB4 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4434)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80253DD0;
                } else {
                    cur_pc = 0x80253DC4;
                }
            }
            0x80253DC4 => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4430)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253DDC; return;
                } else {
                    cur_pc = 0x80253DD0;
                }
            }
            0x80253DD0 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4430)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x640)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80253DDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253ddc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253DDC => {
                cyc += 17;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[24] = 0xBEu64;
                n.r[14] = ((n.r[6] as i32) >> 11) as i64 as u64;
                n.r[9] = ((n.r[5] as i32) >> 11) as i64 as u64;
                n.r[11] = ((n.r[4] as i32) >> 11) as i64 as u64;
                n.r[4] = n.r[11];
                n.r[5] = n.r[9];
                n.r[6] = n.r[14];
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[7] = n.r[16];
                n.r[31] = 0xFFFFFFFF80253E20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.cycles = cyc; n.pc = 0x802CE5BC; return;
            }
            0x80253E20 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4434)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253E90; return;
                } else {
                    cur_pc = 0x80253E30;
                }
            }
            0x80253E30 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253E84; return;
                } else {
                    cur_pc = 0x80253E40;
                }
            }
            0x80253E40 => {
                cyc += 12;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x442C)) as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4420)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4428)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4420), n.r[10] as u32);
                n.r[1] = if n.r[25] < n.r[10] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x80253E74;
                } else {
                    cur_pc = 0x80253E70;
                }
            }
            0x80253E70 => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_add(0x4420), n.r[25] as u32);
                cur_pc = 0x80253E74;
            }
            0x80253E74 => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4434), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253EEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253E84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253e84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253E84 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4434), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x80253EEC;
                } else {
                    cur_pc = 0x80253E90;
                }
            }
            0x80253E90 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80253EB0;
                } else {
                    cur_pc = 0x80253EA0;
                }
            }
            0x80253EA0 => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4434), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x80253EEC;
                } else {
                    cur_pc = 0x80253EB0;
                }
            }
            0x80253EB0 => {
                cyc += 12;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x442C)) as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4420)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x444E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4420), n.r[12] as u32);
                n.r[1] = if (n.r[12] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x80253EE4;
                } else {
                    cur_pc = 0x80253EE0;
                }
            }
            0x80253EE0 => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_add(0x4420), n.r[8] as u32);
                cur_pc = 0x80253EE4;
            }
            0x80253EE4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4434), 0u64 as u8);
                cur_pc = 0x80253EEC;
            }
            0x80253EEC => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4424)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253F10; return;
                } else {
                    cur_pc = 0x80253EFC;
                }
            }
            0x80253EFC => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x444E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4420), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80253F84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253F10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253f10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253F10 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x7650));
                n.fpu_s(33, 4, 8, 0);
                n.fpu_d(62, 0, 6, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x40610000u64;
                if b_taken {
                    cur_pc = 0x80253F84;
                } else {
                    cur_pc = 0x80253F34;
                }
            }
            0x80253F34 => {
                cyc += 7;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(62, 0, 4, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80253F84;
                } else {
                    cur_pc = 0x80253F50;
                }
            }
            0x80253F50 => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x442C)) as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4420)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x444E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4420), n.r[9] as u32);
                n.r[1] = if (n.r[9] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x80253F84;
                } else {
                    cur_pc = 0x80253F80;
                }
            }
            0x80253F80 => {
                cyc += 2;
                n.w32((n.r[1] as u32).wrapping_add(0x4420), n.r[14] as u32);
                cur_pc = 0x80253F84;
            }
            0x80253F84 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x50A0)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x509E)) as i16 as i64 as u64;
                let b_taken = n.r[24] != n.r[15];
                if b_taken {
                    cur_pc = 0x80253FA4;
                } else {
                    cur_pc = 0x80253F9C;
                }
            }
            0x80253F9C => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x8B)) as u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254010; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80253FA8; return;
                }
            }
            0x80253FA4 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x80253FA8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80253fa8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80253FA8 => {
                cyc += 27;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5084));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.fpu_s(1, 8, 10, 18);
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x509E)) as i16 as i64 as u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5090));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(1, 16, 6, 4);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x5094));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5080));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(1, 8, 10, 18);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5098));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x50A0), n.r[8] as u16);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x9A0), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x80254010; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

