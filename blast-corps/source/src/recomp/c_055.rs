// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80254F90 {
            if v_pc < 0x80254780 {
                if v_pc < 0x80254428 {
                    if v_pc < 0x802541E0 {
                        if v_pc >= 0x80254010 && v_pc <= 0x80254030 { f_80254010(n); }
                        else                         if v_pc >= 0x802540B0 && v_pc <= 0x80254138 { f_802540b0(n); }
                        else                         if v_pc >= 0x80254150 && v_pc <= 0x802541D0 { f_80254150(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802541E0 && v_pc <= 0x80254230 { f_802541e0(n); }
                        else                         if v_pc >= 0x80254278 && v_pc <= 0x802542E4 { f_80254278(n); }
                        else                         if v_pc >= 0x80254308 && v_pc <= 0x80254354 { f_80254308(n); }
                        else                         if v_pc >= 0x80254388 && v_pc <= 0x80254420 { f_80254388(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802545E8 {
                        if v_pc >= 0x80254428 && v_pc <= 0x80254454 { f_80254428(n); }
                        else                         if v_pc >= 0x802544D4 && v_pc <= 0x80254508 { f_802544d4(n); }
                        else                         if v_pc >= 0x80254564 && v_pc <= 0x802545D0 { f_80254564(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802545E8 && v_pc <= 0x8025462C { f_802545e8(n); }
                        else                         if v_pc >= 0x80254630 && v_pc <= 0x802546AC { f_80254630(n); }
                        else                         if v_pc >= 0x802546B0 && v_pc <= 0x802546F8 { f_802546b0(n); }
                        else                         if v_pc >= 0x80254700 && v_pc <= 0x80254700 { f_80254700(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80254BE0 {
                    if v_pc < 0x80254954 {
                        if v_pc >= 0x80254780 && v_pc <= 0x802547FC { f_80254780(n); }
                        else                         if v_pc >= 0x80254830 && v_pc <= 0x80254898 { f_80254830(n); }
                        else                         if v_pc >= 0x802548C8 && v_pc <= 0x8025493C { f_802548c8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80254954 && v_pc <= 0x802549D0 { f_80254954(n); }
                        else                         if v_pc >= 0x802549EC && v_pc <= 0x80254A4C { f_802549ec(n); }
                        else                         if v_pc >= 0x80254A94 && v_pc <= 0x80254B2C { f_80254a94(n); }
                        else                         if v_pc >= 0x80254B3C && v_pc <= 0x80254BD4 { f_80254b3c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80254D58 {
                        if v_pc >= 0x80254BE0 && v_pc <= 0x80254C68 { f_80254be0(n); }
                        else                         if v_pc >= 0x80254C78 && v_pc <= 0x80254C78 { f_80254c78(n); }
                        else                         if v_pc >= 0x80254CBC && v_pc <= 0x80254D54 { f_80254cbc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80254D58 && v_pc <= 0x80254DA8 { f_80254d58(n); }
                        else                         if v_pc >= 0x80254DB0 && v_pc <= 0x80254E38 { f_80254db0(n); }
                        else                         if v_pc >= 0x80254E54 && v_pc <= 0x80254EE4 { f_80254e54(n); }
                        else                         if v_pc >= 0x80254EF4 && v_pc <= 0x80254F84 { f_80254ef4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80255834 {
                if v_pc < 0x802553DC {
                    if v_pc < 0x8025515C {
                        if v_pc >= 0x80254F90 && v_pc <= 0x80255020 { f_80254f90(n); }
                        else                         if v_pc >= 0x80255034 && v_pc <= 0x80255070 { f_80255034(n); }
                        else                         if v_pc >= 0x802550B4 && v_pc <= 0x8025514C { f_802550b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025515C && v_pc <= 0x802551E0 { f_8025515c(n); }
                        else                         if v_pc >= 0x802551F0 && v_pc <= 0x80255284 { f_802551f0(n); }
                        else                         if v_pc >= 0x8025529C && v_pc <= 0x80255320 { f_8025529c(n); }
                        else                         if v_pc >= 0x80255334 && v_pc <= 0x80255398 { f_80255334(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802555B8 {
                        if v_pc >= 0x802553DC && v_pc <= 0x80255478 { f_802553dc(n); }
                        else                         if v_pc >= 0x8025547C && v_pc <= 0x80255510 { f_8025547c(n); }
                        else                         if v_pc >= 0x80255520 && v_pc <= 0x80255574 { f_80255520(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802555B8 && v_pc <= 0x80255650 { f_802555b8(n); }
                        else                         if v_pc >= 0x80255658 && v_pc <= 0x802556F4 { f_80255658(n); }
                        else                         if v_pc >= 0x802556FC && v_pc <= 0x80255794 { f_802556fc(n); }
                        else                         if v_pc >= 0x802557A0 && v_pc <= 0x80255830 { f_802557a0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80255BE0 {
                    if v_pc < 0x802559C8 {
                        if v_pc >= 0x80255834 && v_pc <= 0x802558B4 { f_80255834(n); }
                        else                         if v_pc >= 0x802558C8 && v_pc <= 0x802558C8 { f_802558c8(n); }
                        else                         if v_pc >= 0x80255948 && v_pc <= 0x80255948 { f_80255948(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802559C8 && v_pc <= 0x802559C8 { f_802559c8(n); }
                        else                         if v_pc >= 0x802559F8 && v_pc <= 0x80255A78 { f_802559f8(n); }
                        else                         if v_pc >= 0x80255AA0 && v_pc <= 0x80255B40 { f_80255aa0(n); }
                        else                         if v_pc >= 0x80255B48 && v_pc <= 0x80255BD8 { f_80255b48(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80255DC8 {
                        if v_pc >= 0x80255BE0 && v_pc <= 0x80255C7C { f_80255be0(n); }
                        else                         if v_pc >= 0x80255C8C && v_pc <= 0x80255CE8 { f_80255c8c(n); }
                        else                         if v_pc >= 0x80255D20 && v_pc <= 0x80255DB8 { f_80255d20(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80255DC8 && v_pc <= 0x80255E60 { f_80255dc8(n); }
                        else                         if v_pc >= 0x80255E68 && v_pc <= 0x80255EE0 { f_80255e68(n); }
                        else                         if v_pc >= 0x80255F1C && v_pc <= 0x80255F70 { f_80255f1c(n); }
                        else                         if v_pc >= 0x80255FBC && v_pc <= 0x80255FEC { f_80255fbc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80254010 || nxt > 0x80255FEC { return; }
    }
}

pub fn f_80254010(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254010 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x9A0)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254178; return;
                } else {
                    cur_pc = 0x80254020;
                }
            }
            0x80254020 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4412)) as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254178; return;
                } else {
                    cur_pc = 0x80254030;
                }
            }
            0x80254030 => {
                cyc += 33;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5090));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x7648));
                n.fpu_s(33, 4, 6, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(2, 10, 4, 16);
                n.fpu_d(32, 18, 10, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x5090));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 6, 18, 8);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x5084));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5094));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7640));
                n.fpu_s(33, 16, 4, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(2, 8, 16, 10);
                n.fpu_d(32, 6, 8, 0);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x5094));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 16, 6, 4);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5098));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7638));
                n.fpu_s(33, 8, 10, 0);
                n.cycles = cyc; n.pc = 0x802540B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802540b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802540B0 => {
                cyc += 16;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(2, 16, 8, 4);
                n.fpu_d(32, 10, 16, 0);
                n.fpu_s(33, 16, 18, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x5098));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x5080));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 4, 10, 8);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x7630));
                n.fpu_d(60, 0, 16, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802541B4; return;
                } else {
                    cur_pc = 0x802540F0;
                }
            }
            0x802540F0 => {
                cyc += 6;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x7628));
                n.fpu_s(33, 4, 18, 0);
                n.fpu_d(60, 0, 16, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802541B4; return;
                } else {
                    cur_pc = 0x80254108;
                }
            }
            0x80254108 => {
                cyc += 6;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x7620));
                n.fpu_s(33, 8, 10, 0);
                n.fpu_d(60, 0, 8, 18);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802541B4; return;
                } else {
                    cur_pc = 0x80254120;
                }
            }
            0x80254120 => {
                cyc += 6;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x7618));
                n.fpu_s(33, 4, 10, 0);
                n.fpu_d(60, 0, 16, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802541B4; return;
                } else {
                    cur_pc = 0x80254138;
                }
            }
            0x80254138 => {
                cyc += 6;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x7610));
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(60, 0, 8, 18);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802541B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80254150; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254150(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254150 => {
                cyc += 6;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7608));
                n.fpu_s(33, 10, 6, 0);
                n.fpu_d(60, 0, 4, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802541B4;
                } else {
                    cur_pc = 0x80254168;
                }
            }
            0x80254168 => {
                cyc += 4;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x9A0), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x802541B4;
                } else {
                    cur_pc = 0x80254178;
                }
            }
            0x80254178 => {
                cyc += 16;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5078));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x1u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x5084));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x507C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5080));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x9A0), n.r[11] as u8);
                cur_pc = 0x802541B4;
            }
            0x802541B4 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7418)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802541D0;
                } else {
                    cur_pc = 0x802541C4;
                }
            }
            0x802541C4 => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), n.r[14] as u32);
                cur_pc = 0x802541D0;
            }
            0x802541D0 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x741C)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254338; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802541E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802541e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802541E0 => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x20000000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x1000u64;
                n.r[8] = n.r[12] & n.r[1];
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[13] & 0x206u64;
                if b_taken {
                    cur_pc = 0x8025420C;
                } else {
                    cur_pc = 0x80254204;
                }
            }
            0x80254204 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254338; return;
                } else {
                    cur_pc = 0x8025420C;
                }
            }
            0x8025420C => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7418)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x49DC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x49D8)) as i32 as i64 as u64;
                n.r[7] = n.r[15];
                n.r[31] = 0xFFFFFFFF80254230u64;
                n.r[6] = ((n.r[15] as i32) >> 31) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4B7C; return;
            }
            0x80254230 => {
                cyc += 18;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7418)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[10] as i32) >> 1) as i64 as u64;
                n.r[15] = n.r[25];
                n.r[14] = ((n.r[25] as i32) >> 31) as i64 as u64;
                n.r[25] = ((n.r[3] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r[25];
                n.r[24] = ((n.r[2] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[3] < n.r[15] { 1 } else { 0 };
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[11] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x49DC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x49D8)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80254278u64;
                n.r[7] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254278(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254278 => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7418)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[3] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[7] = n.r[12];
                n.r[31] = 0xFFFFFFFF8025429Cu64;
                n.r[6] = ((n.r[12] as i32) >> 31) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4B7C; return;
            }
            0x8025429C => {
                cyc += 18;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7418)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[13] as i32) >> 1) as i64 as u64;
                n.r[11] = n.r[8];
                n.r[15] = ((n.r[3] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as i32) >> 31) as i64 as u64;
                n.r[14] = ((n.r[2] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r[15];
                n.r[1] = if n.r[3] < n.r[11] { 1 } else { 0 };
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[9] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x49DC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x49D8)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802542E4u64;
                n.r[7] = 0x2710u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x802542E4 => {
                cyc += 9;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7418)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[3] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[7] = n.r[24];
                n.r[31] = 0xFFFFFFFF80254308u64;
                n.r[6] = ((n.r[24] as i32) >> 31) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4B7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254308(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254308 => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7418)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as i32) >> 1) as i64 as u64;
                n.r[9] = n.r[12];
                n.r[11] = ((n.r[3] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as i32) >> 31) as i64 as u64;
                n.r[10] = ((n.r[2] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r[11];
                n.r[1] = if n.r[3] < n.r[9] { 1 } else { 0 };
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x80254344;
                } else {
                    cur_pc = 0x80254338;
                }
            }
            0x80254338 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xBC), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), 0u32);
                cur_pc = 0x80254344;
            }
            0x80254344 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x741C)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254388; return;
                } else {
                    cur_pc = 0x80254354;
                }
            }
            0x80254354 => {
                cyc += 14;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7418)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x741C), n.r[15] as u8);
                n.r[1] = 0x6u64;
                n.div(n.r[24] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.r[12] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), n.r[12] as u32);
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80254388; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254388(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254388 => {
                cyc += 20;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 10, 6);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.fpu_s(33, 4, 10, 0);
                n.fpu_w(32, 10, 6);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                cur_pc = 0x802543D4;
            }
            0x802543D4 => {
                cyc += 14;
                n.fpu_d(3, 8, 4, 16);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[25] = n.r[15] & 0x2u64;
                n.fpu_s(33, 4, 10, 0);
                n.fpu_mtc1(10, n.r[11] as u32);
                n.fpu_d(32, 18, 8, 0);
                n.fpu_d(3, 8, 4, 16);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xB4));
                n.fpu_w(32, 4, 10);
                n.fpu_s(33, 16, 4, 0);
                n.fpu_d(32, 6, 8, 0);
                n.fpu_mtc1(8, 0u32);
                cur_pc = 0x80254408;
            }
            0x80254408 => {
                cyc += 6;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xB0));
                n.fpu_d(3, 10, 16, 8);
                n.fpu_d(32, 4, 10, 0);
                let b_taken = n.r[24] != 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xAC));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254428; return;
                } else {
                    cur_pc = 0x80254420;
                }
            }
            0x80254420 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254508; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80254428; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254428(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254428 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7410)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254508; return;
                } else {
                    cur_pc = 0x80254438;
                }
            }
            0x80254438 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x6A04)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254508; return;
                } else {
                    cur_pc = 0x80254454;
                }
            }
            0x80254454 => {
                cyc += 33;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5084));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x49F8));
                n.fpu_s(1, 8, 18, 16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5084));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(2, 18, 8, 10);
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 8, 18, 16);
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x49F8));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(1, 18, 6, 10);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xB4));
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(2, 8, 18, 16);
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(1, 16, 4, 18);
                n.fpu_s(0, 10, 8, 6);
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x49F8));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xB0));
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(2, 6, 16, 8);
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x49F8));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x7600));
                n.fpu_s(33, 16, 18, 0);
                n.cycles = cyc; n.pc = 0x802544D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802544d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802544D4 => {
                cyc += 4;
                n.fpu_d(60, 0, 8, 16);
                n.fpu_s(0, 4, 6, 10);
                let b_taken = !n.fpu_cond();
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xAC));
                if b_taken {
                    cur_pc = 0x80254508;
                } else {
                    cur_pc = 0x802544E4;
                }
            }
            0x802544E4 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x49F8));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x75F8));
                n.fpu_s(33, 10, 6, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(1, 18, 10, 4);
                n.fpu_d(32, 16, 18, 0);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x49F8));
                cur_pc = 0x80254508;
            }
            0x80254508 => {
                cyc += 24;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x5084));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 8, 6);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_mtc1(11, 0u32);
                n.fpu_w(32, 18, 4);
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0x42000000u64;
                n.fpu_s(0, 16, 10, 18);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(3, 6, 16, 8);
                n.fpu_mtc1(16, n.r[10] as u32);
                n.fpu_s(2, 18, 4, 10);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_w(32, 8, 16);
                n.fpu_s(0, 4, 18, 8);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xB4));
                n.cycles = cyc; n.pc = 0x80254564; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254564(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254564 => {
                cyc += 10;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x7C));
                n.fpu_s(3, 16, 4, 10);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(1, 8, 18, 6);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x84));
                n.fpu_d(60, 0, 4, 10);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x78));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802545A4;
                } else {
                    cur_pc = 0x8025458C;
                }
            }
            0x8025458C => {
                cyc += 7;
                n.fpu_mtc1(17, 0u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(1, 18, 16, 4);
                n.fpu_d(32, 6, 18, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x84));
                cur_pc = 0x802545A4;
            }
            0x802545A4 => {
                cyc += 11;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xAC));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x78));
                n.fpu_mtc1(19, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(1, 16, 8, 10);
                n.fpu_s(33, 4, 16, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x80));
                n.fpu_d(60, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802545E8; return;
                } else {
                    cur_pc = 0x802545D0;
                }
            }
            0x802545D0 => {
                cyc += 7;
                n.fpu_mtc1(7, 0u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(1, 8, 6, 4);
                n.fpu_d(32, 10, 8, 0);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x80));
                n.cycles = cyc; n.pc = 0x802545E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802545e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802545E8 => {
                cyc += 9;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x84));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(60, 0, 6, 18);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8025462C;
                } else {
                    cur_pc = 0x8025460C;
                }
            }
            0x8025460C => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x80));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 8, 4, 0);
                n.fpu_d(60, 0, 10, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254700; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80254630; return;
                }
            }
            0x8025462C => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x80254630; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254630(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254630 => {
                cyc += 32;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5084));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_mtc1(8, n.r[11] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xAC));
                n.fpu_s(2, 4, 18, 6);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 8);
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0x42000000u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.fpu_s(0, 16, 4, 10);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.fpu_s(3, 6, 16, 18);
                n.fpu_mtc1(16, n.r[14] as u32);
                n.fpu_s(2, 10, 8, 4);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 18, 16);
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0x42000000u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(0, 6, 10, 18);
                cur_pc = 0x802546AC;
            }
            0x802546AC => {
                cyc += 2;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.cycles = cyc; n.pc = 0x802546B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802546b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802546B0 => {
                cyc += 18;
                n.fpu_s(3, 4, 6, 8);
                n.fpu_mtc1(6, n.r[15] as u32);
                n.fpu_s(2, 18, 16, 10);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_w(32, 8, 6);
                n.fpu_mtc1(6, 0u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_s(0, 4, 18, 8);
                n.fpu_mtc1(8, 0u32);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(3, 10, 4, 16);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x24));
                n.r[31] = 0xFFFFFFFF802546F8u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.cycles = cyc; n.pc = 0x802D5F60; return;
            }
            0x802546F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802547FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80254700; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254700(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254700 => {
                cyc += 33;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xB4));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 16, 4, 0);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xAC));
                n.fpu_d(0, 6, 16, 10);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_d(32, 18, 6, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.fpu_d(0, 10, 4, 16);
                n.r[6] = n.fpu_mfc1(18);
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5084));
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[24] as u32);
                n.fpu_d(32, 6, 10, 0);
                n.fpu_s(2, 4, 18, 8);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 16);
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0x42000000u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80254780; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254780(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254780 => {
                cyc += 31;
                n.fpu_s(0, 6, 4, 10);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(3, 8, 6, 18);
                n.fpu_mtc1(6, n.r[25] as u32);
                n.fpu_s(2, 10, 16, 4);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_w(32, 18, 6);
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0x42000000u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(0, 8, 10, 18);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(3, 4, 8, 16);
                n.fpu_mtc1(8, n.r[13] as u32);
                n.fpu_s(2, 18, 6, 10);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_w(32, 16, 8);
                n.fpu_mtc1(8, 0u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_s(0, 4, 18, 16);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(3, 10, 4, 6);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x24));
                n.r[31] = 0xFFFFFFFF802547FCu64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.cycles = cyc; n.pc = 0x802D5F60; return;
            }
            0x802547FC => {
                cyc += 13;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5084));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xB4));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x508C));
                n.fpu_s(1, 10, 4, 6);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xAC));
                n.fpu_s(1, 4, 18, 16);
                n.fpu_s(2, 8, 10, 10);
                n.fpu_s(2, 6, 4, 4);
                n.r[31] = 0xFFFFFFFF80254830u64;
                n.fpu_s(0, 12, 8, 6);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254830(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254830 => {
                cyc += 10;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x98));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 18, 10, 0);
                n.fpu_d(60, 0, 18, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    cur_pc = 0x80254864;
                } else {
                    cur_pc = 0x80254858;
                }
            }
            0x80254858 => {
                cyc += 4;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x98));
                cur_pc = 0x80254864;
            }
            0x80254864 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5084));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xB4));
                n.fpu_s(62, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802548D8; return;
                } else {
                    cur_pc = 0x80254880;
                }
            }
            0x80254880 => {
                cyc += 6;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x508C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xAC));
                n.fpu_s(62, 0, 18, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802548D8; return;
                } else {
                    cur_pc = 0x80254898;
                }
            }
            0x80254898 => {
                cyc += 12;
                n.fpu_s(1, 16, 8, 6);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x75F0));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_s(33, 4, 16, 0);
                n.fpu_d(2, 18, 4, 10);
                n.fpu_s(33, 6, 8, 0);
                n.fpu_d(3, 16, 18, 6);
                n.fpu_d(13, 4, 16, 0);
                n.r[4] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802548C8u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802548c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802548C8 => {
                cyc += 5;
                n.r[8] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4452), n.r[8] as u16);
                n.w8((n.r[29] as u32).wrapping_add(0x67), 0u64 as u8);
                cur_pc = 0x802548D8;
            }
            0x802548D8 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x5084));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xB4));
                n.fpu_s(62, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254954; return;
                } else {
                    cur_pc = 0x802548F4;
                }
            }
            0x802548F4 => {
                cyc += 6;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x508C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xAC));
                n.fpu_s(60, 0, 18, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254954; return;
                } else {
                    cur_pc = 0x8025490C;
                }
            }
            0x8025490C => {
                cyc += 12;
                n.fpu_s(1, 16, 6, 18);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x75E8));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_s(33, 4, 16, 0);
                n.fpu_d(2, 8, 4, 10);
                n.fpu_s(33, 18, 6, 0);
                n.fpu_d(3, 16, 8, 18);
                n.fpu_d(13, 4, 16, 0);
                n.r[4] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF8025493Cu64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x8025493C => {
                cyc += 7;
                n.r[10] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x67), n.r[14] as u8);
                n.w16((n.r[1] as u32).wrapping_add(0x4452), n.r[11] as u16);
                n.cycles = cyc; n.pc = 0x80254954; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254954(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254954 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5084));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xB4));
                n.fpu_s(60, 0, 10, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x802549D0;
                } else {
                    cur_pc = 0x80254970;
                }
            }
            0x80254970 => {
                cyc += 6;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x508C));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xAC));
                n.fpu_s(60, 0, 8, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802549D0;
                } else {
                    cur_pc = 0x80254988;
                }
            }
            0x80254988 => {
                cyc += 12;
                n.fpu_s(1, 16, 6, 10);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x75E0));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_s(33, 4, 16, 0);
                n.fpu_d(2, 18, 4, 8);
                n.fpu_s(33, 10, 6, 0);
                n.fpu_d(3, 16, 18, 10);
                n.fpu_d(13, 4, 16, 0);
                n.r[4] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802549B8u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x802549B8 => {
                cyc += 7;
                n.r[24] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x2u64;
                n.w8((n.r[29] as u32).wrapping_add(0x67), n.r[13] as u8);
                n.w16((n.r[1] as u32).wrapping_add(0x4452), n.r[25] as u16);
                cur_pc = 0x802549D0;
            }
            0x802549D0 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5084));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xB4));
                n.fpu_s(60, 0, 8, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254A4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802549EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802549ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802549EC => {
                cyc += 6;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x508C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xAC));
                n.fpu_s(62, 0, 10, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80254A4C;
                } else {
                    cur_pc = 0x80254A04;
                }
            }
            0x80254A04 => {
                cyc += 12;
                n.fpu_s(1, 16, 18, 10);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x75D8));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_s(33, 4, 16, 0);
                n.fpu_d(2, 6, 4, 8);
                n.fpu_s(33, 10, 18, 0);
                n.fpu_d(3, 16, 6, 10);
                n.fpu_d(13, 4, 16, 0);
                n.r[4] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80254A34u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80254A34 => {
                cyc += 7;
                n.r[8] = ((n.r[2] as i32) >> 4) as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xC00)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x3u64;
                n.w8((n.r[29] as u32).wrapping_add(0x67), n.r[10] as u8);
                n.w16((n.r[1] as u32).wrapping_add(0x4452), n.r[9] as u16);
                cur_pc = 0x80254A4C;
            }
            0x80254A4C => {
                cyc += 18;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5084));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xB4));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x508C));
                n.fpu_s(1, 6, 8, 18);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xAC));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(1, 8, 16, 4);
                n.fpu_s(2, 10, 6, 6);
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5088));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xB0));
                n.fpu_s(2, 18, 8, 8);
                n.fpu_s(1, 8, 16, 4);
                n.fpu_s(0, 6, 10, 18);
                n.fpu_s(2, 10, 8, 8);
                n.r[31] = 0xFFFFFFFF80254A94u64;
                n.fpu_s(0, 12, 6, 10);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254a94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254A94 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5088));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xB0));
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_s(62, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80254AF0;
                } else {
                    cur_pc = 0x80254AB4;
                }
            }
            0x80254AB4 => {
                cyc += 12;
                n.fpu_s(1, 4, 18, 16);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x75D0));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_s(33, 8, 4, 0);
                n.fpu_d(2, 10, 8, 6);
                n.fpu_s(33, 16, 18, 0);
                n.fpu_d(3, 4, 10, 16);
                n.fpu_d(13, 8, 4, 0);
                n.r[4] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF80254AE4u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80254AE4 => {
                cyc += 3;
                n.r[14] = ((n.r[2] as i32) >> 3) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254B3C; return;
                } else {
                    cur_pc = 0x80254AF0;
                }
            }
            0x80254AF0 => {
                cyc += 15;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5088));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xB0));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x75C8));
                n.fpu_s(1, 10, 6, 18);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_s(33, 16, 10, 0);
                n.fpu_s(33, 18, 6, 0);
                n.fpu_d(2, 8, 16, 4);
                n.fpu_d(3, 10, 8, 18);
                n.fpu_d(13, 16, 10, 0);
                n.r[4] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF80254B2Cu64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80254B2C => {
                cyc += 5;
                n.r[24] = ((n.r[2] as i32) >> 3) as i64 as u64;
                n.r[25] = 0x1000u64;
                n.r[13] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[13] as u16);
                n.cycles = cyc; n.pc = 0x80254B3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254b3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254B3C => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5088));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xB0));
                n.fpu_s(62, 0, 6, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254BE0; return;
                } else {
                    cur_pc = 0x80254B58;
                }
            }
            0x80254B58 => {
                cyc += 14;
                n.fpu_s(1, 18, 4, 6);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x75C0));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x75B8));
                n.fpu_s(33, 10, 18, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(2, 4, 10, 16);
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x75B0));
                n.fpu_d(3, 18, 4, 6);
                n.fpu_d(60, 0, 8, 18);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x80254B98;
                } else {
                    cur_pc = 0x80254B90;
                }
            }
            0x80254B90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_ldc1(20, (n.r[1] as u32).wrapping_sub(0x75A8));
                if b_taken {
                    cur_pc = 0x80254BC4;
                } else {
                    cur_pc = 0x80254B98;
                }
            }
            0x80254B98 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x5088));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xB0));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x75A0));
                n.fpu_s(1, 4, 10, 16);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7598));
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(2, 18, 6, 8);
                n.fpu_d(3, 20, 18, 10);
                cur_pc = 0x80254BC4;
            }
            0x80254BC4 => {
                cyc += 4;
                n.fpu_d(13, 16, 20, 0);
                n.r[4] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF80254BD4u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80254BD4 => {
                cyc += 3;
                n.r[8] = ((n.r[2] as i32) >> 3) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254C78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80254BE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254be0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254BE0 => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7590));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5088));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xB0));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x7588));
                n.fpu_s(1, 18, 6, 8);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x7580));
                n.fpu_s(33, 10, 18, 0);
                n.fpu_d(2, 6, 10, 16);
                n.fpu_d(3, 18, 6, 8);
                n.fpu_d(60, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x80254C2C;
                } else {
                    cur_pc = 0x80254C24;
                }
            }
            0x80254C24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_ldc1(20, (n.r[1] as u32).wrapping_sub(0x7578));
                if b_taken {
                    cur_pc = 0x80254C58;
                } else {
                    cur_pc = 0x80254C2C;
                }
            }
            0x80254C2C => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5088));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xB0));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7570));
                n.fpu_s(1, 6, 10, 16);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7568));
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(2, 18, 8, 4);
                n.fpu_d(3, 20, 18, 10);
                cur_pc = 0x80254C58;
            }
            0x80254C58 => {
                cyc += 4;
                n.fpu_d(13, 16, 20, 0);
                n.r[4] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF80254C68u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80254C68 => {
                cyc += 5;
                n.r[10] = ((n.r[2] as i32) >> 3) as i64 as u64;
                n.r[11] = 0x1000u64;
                n.r[14] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u16);
                n.cycles = cyc; n.pc = 0x80254C78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254c78(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254C78 => {
                cyc += 17;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4454), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x5084)) as i32 as i64 as u64;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0xB4));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0xB0));
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = 0xFFFFFFFF80254CBCu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80254E54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254cbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254CBC => {
                cyc += 30;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5084));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xB4));
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x9C));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x9C));
                n.fpu_s(1, 10, 4, 18);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xB0));
                n.fpu_s(2, 6, 10, 16);
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 8, 6, 18);
                n.fpu_s(1, 6, 4, 10);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xAC));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xA8));
                n.fpu_s(2, 18, 6, 16);
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_s(0, 8, 18, 10);
                n.fpu_s(1, 18, 4, 6);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x84));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xA4));
                n.fpu_s(2, 10, 18, 16);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 18, 4, 0);
                n.fpu_d(60, 0, 16, 18);
                n.fpu_s(0, 8, 10, 6);
                let b_taken = n.fpu_cond();
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xA0));
                if b_taken {
                    cur_pc = 0x80254D54;
                } else {
                    cur_pc = 0x80254D34;
                }
            }
            0x80254D34 => {
                cyc += 9;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x80));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 6, 10, 0);
                n.fpu_d(60, 0, 8, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254DB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80254D58; return;
                }
            }
            0x80254D54 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x80254D58; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254d58(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254D58 => {
                cyc += 20;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x5084));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(8, 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF80254DA8u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x802D62A8; return;
            }
            0x80254DA8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254E38; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80254DB0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254db0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254DB0 => {
                cyc += 33;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xA8));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 18, 4, 0);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xA0));
                n.fpu_d(0, 10, 18, 16);
                n.fpu_mtc1(18, 0u32);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_d(32, 6, 10, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.fpu_d(0, 16, 4, 18);
                n.r[5] = n.fpu_mfc1(6);
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x5084));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(32, 10, 16, 0);
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x5088));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x508C));
                n.r[1] = 0x3F800000u64;
                n.r[7] = n.fpu_mfc1(10);
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x20));
                cur_pc = 0x80254E30;
            }
            0x80254E30 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80254E38u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x1C));
                n.cycles = cyc; n.pc = 0x802D62A8; return;
            }
            0x80254E38 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x38));
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254e54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254E54 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4456)) as u64;
                cur_pc = 0x80254E5C;
            }
            0x80254E5C => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = if n.r[14] < 0x13u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                n.fpu_swc1(12, (n.r[29] as u32).wrapping_add(0x30));
                let b_taken = n.r[1] == 0u64;
                n.fpu_swc1(14, (n.r[29] as u32).wrapping_add(0x34));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254E7C;
                }
            }
            0x80254E7C => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x7560)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80254E94 => {
                cyc += 4;
                n.r[1] = 0x40600000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254EA4;
                }
            }
            0x80254EA4 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x7514));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254EB4;
                }
            }
            0x80254EB4 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x7510));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254EC4;
                }
            }
            0x80254EC4 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x750C));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254ED4;
                }
            }
            0x80254ED4 => {
                cyc += 4;
                n.r[1] = 0x40A00000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254EE4;
                }
            }
            0x80254EE4 => {
                cyc += 4;
                n.r[1] = 0x40A00000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80254EF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254ef4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254EF4 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x7508));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254F04;
                }
            }
            0x80254F04 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x7504));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254F14;
                }
            }
            0x80254F14 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x7500));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254F24;
                }
            }
            0x80254F24 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x74FC));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254F34;
                }
            }
            0x80254F34 => {
                cyc += 4;
                n.r[1] = 0x40A00000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254F44;
                }
            }
            0x80254F44 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x74F8));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254F54;
                }
            }
            0x80254F54 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x74F4));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254F64;
                }
            }
            0x80254F64 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x74F0));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254F74;
                }
            }
            0x80254F74 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x74EC));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x2C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80254F90; return;
                } else {
                    cur_pc = 0x80254F84;
                }
            }
            0x80254F84 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x74E8));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x2C));
                n.cycles = cyc; n.pc = 0x80254F90; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80254f90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80254F90 => {
                cyc += 21;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x34));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_s(1, 4, 16, 18);
                n.fpu_s(1, 16, 8, 10);
                n.fpu_s(2, 6, 4, 4);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x44));
                n.fpu_s(2, 18, 16, 16);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_s(1, 10, 4, 8);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_s(2, 16, 10, 10);
                n.fpu_s(0, 4, 6, 18);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x20));
                n.r[31] = 0xFFFFFFFF80254FE4u64;
                n.fpu_s(0, 12, 4, 16);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x80254FE4 => {
                cyc += 10;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x2C));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x74E4));
                n.fpu_s(2, 6, 8, 10);
                n.fpu_s(60, 0, 18, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x80255020;
                } else {
                    cur_pc = 0x8025500C;
                }
            }
            0x8025500C => {
                cyc += 6;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x74E0));
                n.fpu_s(1, 16, 6, 4);
                n.fpu_s(3, 18, 16, 8);
                n.fpu_s(1, 6, 10, 18);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x2C));
                cur_pc = 0x80255020;
            }
            0x80255020 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_lwc1(0, (n.r[29] as u32).wrapping_add(0x2C));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255034(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255034 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.multu(n.r[14] as u32, n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                n.r[15] = n.lo;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF80255070u64;
                n.fpu_s(0, 12, 6, 6);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x80255070 => {
                cyc += 17;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x34));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x74D8));
                n.fpu_s(33, 10, 8, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(3, 18, 10, 16);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x74D0));
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_d(32, 4, 18, 0);
                n.fpu_s(33, 6, 4, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_d(2, 10, 6, 8);
                n.fpu_d(32, 16, 10, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF802550B4u64;
                n.fpu_s(6, 12, 16, 0);
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802550b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802550B4 => {
                cyc += 14;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_s(2, 4, 0, 18);
                n.fpu_s(13, 6, 4, 0);
                n.fpu_s(2, 8, 18, 18);
                n.r[25] = n.fpu_mfc1(6);
                n.multu(n.r[25] as u32, n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[8] = n.lo;
                n.fpu_mtc1(10, n.r[8] as u32);
                n.fpu_w(32, 16, 10);
                n.r[31] = 0xFFFFFFFF802550ECu64;
                n.fpu_s(1, 12, 8, 16);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x802550EC => {
                cyc += 10;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x34));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x74C8));
                n.fpu_s(13, 4, 0, 0);
                n.fpu_s(33, 18, 6, 0);
                n.r[10] = n.fpu_mfc1(4);
                n.fpu_d(62, 0, 10, 18);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x8025514C;
                } else {
                    cur_pc = 0x80255114;
                }
            }
            0x80255114 => {
                cyc += 5;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x74C0));
                n.fpu_d(60, 0, 18, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8025514C;
                } else {
                    cur_pc = 0x80255128;
                }
            }
            0x80255128 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_mtc1(17, 0u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(4, n.r[11] as u32);
                n.fpu_w(33, 6, 4);
                n.fpu_d(1, 10, 16, 6);
                n.fpu_d(13, 18, 10, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x20));
                cur_pc = 0x8025514C;
            }
            0x8025514C => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (-100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[13] as i64) < (101i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255168; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025515C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025515c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025515C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80255168;
                } else {
                    cur_pc = 0x80255164;
                }
            }
            0x80255164 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                cur_pc = 0x80255168;
            }
            0x80255168 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80255190 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7430)) as u64;
                cur_pc = 0x80255198;
            }
            0x80255198 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255618; return;
                } else {
                    cur_pc = 0x802551A8;
                }
            }
            0x802551A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802551B0u64;
                n.cycles = cyc; n.pc = 0x80255628; return;
            }
            0x802551B0 => {
                cyc += 4;
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[2] as u8);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255238; return;
                } else {
                    cur_pc = 0x802551C0;
                }
            }
            0x802551C0 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0xC21)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802551E0;
                } else {
                    cur_pc = 0x802551D0;
                }
            }
            0x802551D0 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0xC27)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255200; return;
                } else {
                    cur_pc = 0x802551E0;
                }
            }
            0x802551E0 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC1E)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255238; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802551F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802551f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802551F0 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC24)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80255238;
                } else {
                    cur_pc = 0x80255200;
                }
            }
            0x80255200 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x104u64;
                if b_taken {
                    cur_pc = 0x80255224;
                } else {
                    cur_pc = 0x8025521C;
                }
            }
            0x8025521C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80255238;
                } else {
                    cur_pc = 0x80255224;
                }
            }
            0x80255224 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xD0u64;
                n.r[31] = 0xFFFFFFFF80255238u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80255238 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xC21)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255334; return;
                } else {
                    cur_pc = 0x80255248;
                }
            }
            0x80255248 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0xC27)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255334; return;
                } else {
                    cur_pc = 0x80255258;
                }
            }
            0x80255258 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x441C)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255334; return;
                } else {
                    cur_pc = 0x80255268;
                }
            }
            0x80255268 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x441D)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255334; return;
                } else {
                    cur_pc = 0x80255278;
                }
            }
            0x80255278 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255334; return;
                } else {
                    cur_pc = 0x80255284;
                }
            }
            0x80255284 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x2000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802552A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025529C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025529c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025529C => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255334; return;
                } else {
                    cur_pc = 0x802552A4;
                }
            }
            0x802552A0 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x802552A4;
            }
            0x802552A4 => {
                cyc += 15;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x74B8));
                n.fpu_s(33, 6, 4, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(0, 10, 6, 8);
                n.fpu_d(32, 16, 10, 0);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x4418));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x74B0));
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(62, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802552F4;
                } else {
                    cur_pc = 0x802552E0;
                }
            }
            0x802552E0 => {
                cyc += 6;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x74A8));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(1, 8, 18, 6);
                n.fpu_d(32, 10, 8, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x4418));
                cur_pc = 0x802552F4;
            }
            0x802552F4 => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x441C), n.r[9] as u8);
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80255320;
                } else {
                    cur_pc = 0x80255314;
                }
            }
            0x80255314 => {
                cyc += 3;
                n.r[1] = 0x40u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255334; return;
                } else {
                    cur_pc = 0x80255320;
                }
            }
            0x80255320 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDDu64;
                n.r[31] = 0xFFFFFFFF80255334u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255334(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255334 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x441C)) as u64;
                let b_taken = n.r[14] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255414; return;
                } else {
                    cur_pc = 0x80255344;
                }
            }
            0x80255344 => {
                cyc += 7;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4418));
                n.fpu_s(60, 0, 16, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x40080000u64;
                if b_taken {
                    cur_pc = 0x80255398;
                } else {
                    cur_pc = 0x80255360;
                }
            }
            0x80255360 => {
                cyc += 10;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(0, 8, 18, 6);
                n.fpu_d(32, 10, 8, 0);
                n.fpu_s(62, 0, 4, 10);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x4414));
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255414; return;
                } else {
                    cur_pc = 0x80255388;
                }
            }
            0x80255388 => {
                cyc += 4;
                n.w8((n.r[1] as u32).wrapping_add(0x441C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x4414));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255414; return;
                } else {
                    cur_pc = 0x80255398;
                }
            }
            0x80255398 => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0x40080000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(0, 8, 18, 6);
                n.fpu_d(32, 10, 8, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x74A0));
                n.fpu_s(33, 4, 10, 0);
                n.fpu_d(62, 0, 16, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255414; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802553DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802553dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802553DC => {
                cyc += 11;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x7498));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(1, 6, 4, 18);
                n.fpu_d(32, 8, 6, 0);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x4418));
                n.fpu_s(62, 0, 10, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x80255414;
                } else {
                    cur_pc = 0x80255408;
                }
            }
            0x80255408 => {
                cyc += 4;
                n.w8((n.r[1] as u32).wrapping_add(0x441C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x4414));
                cur_pc = 0x80255414;
            }
            0x80255414 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0xC1E)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255510; return;
                } else {
                    cur_pc = 0x80255424;
                }
            }
            0x80255424 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0xC24)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255510; return;
                } else {
                    cur_pc = 0x80255434;
                }
            }
            0x80255434 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x441C)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255510; return;
                } else {
                    cur_pc = 0x80255444;
                }
            }
            0x80255444 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x441D)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255510; return;
                } else {
                    cur_pc = 0x80255454;
                }
            }
            0x80255454 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255510; return;
                } else {
                    cur_pc = 0x80255460;
                }
            }
            0x80255460 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x2000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025547C; return;
                } else {
                    cur_pc = 0x80255478;
                }
            }
            0x80255478 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255510; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80255480; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025547c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025547C => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x80255480;
            }
            0x80255480 => {
                cyc += 15;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x7490));
                n.fpu_s(33, 4, 16, 0);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(1, 6, 4, 18);
                n.fpu_mtc1(17, 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(32, 8, 6, 0);
                n.fpu_s(33, 10, 8, 0);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x4418));
                n.fpu_d(60, 0, 10, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802554D0;
                } else {
                    cur_pc = 0x802554BC;
                }
            }
            0x802554BC => {
                cyc += 6;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7488));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(0, 18, 10, 4);
                n.fpu_d(32, 6, 18, 0);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x4418));
                cur_pc = 0x802554D0;
            }
            0x802554D0 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x441D), n.r[11] as u8);
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802554FC;
                } else {
                    cur_pc = 0x802554F0;
                }
            }
            0x802554F0 => {
                cyc += 3;
                n.r[1] = 0x40u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x80255510;
                } else {
                    cur_pc = 0x802554FC;
                }
            }
            0x802554FC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDCu64;
                n.r[31] = 0xFFFFFFFF80255510u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x80255510 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x441D)) as u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802555F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80255520; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255520(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255520 => {
                cyc += 7;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x4418));
                n.fpu_s(60, 0, 16, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x40080000u64;
                if b_taken {
                    cur_pc = 0x80255574;
                } else {
                    cur_pc = 0x8025553C;
                }
            }
            0x8025553C => {
                cyc += 10;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 10, 8, 0);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(1, 18, 10, 4);
                n.fpu_d(32, 6, 18, 0);
                n.fpu_s(62, 0, 6, 16);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x4414));
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802555F0; return;
                } else {
                    cur_pc = 0x80255564;
                }
            }
            0x80255564 => {
                cyc += 4;
                n.w8((n.r[1] as u32).wrapping_add(0x441D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x4414));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802555F0; return;
                } else {
                    cur_pc = 0x80255574;
                }
            }
            0x80255574 => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0x40080000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 10, 8, 0);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(1, 18, 10, 4);
                n.fpu_mtc1(9, 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(32, 6, 18, 0);
                n.fpu_s(33, 16, 6, 0);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x4414));
                n.fpu_d(60, 0, 16, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802555F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802555B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802555b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802555B8 => {
                cyc += 11;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7480));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_d(0, 4, 16, 10);
                n.fpu_d(32, 18, 4, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x4418));
                n.fpu_s(62, 0, 18, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x802555F0;
                } else {
                    cur_pc = 0x802555E4;
                }
            }
            0x802555E4 => {
                cyc += 4;
                n.w8((n.r[1] as u32).wrapping_add(0x441D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x4414));
                cur_pc = 0x802555F0;
            }
            0x802555F0 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x441D)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80255610;
                } else {
                    cur_pc = 0x80255600;
                }
            }
            0x80255600 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x441C)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80255618;
                } else {
                    cur_pc = 0x80255610;
                }
            }
            0x80255610 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80255618u64;
                n.r[4] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A45D4; return;
            }
            0x80255618 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80255628 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                cur_pc = 0x80255630;
            }
            0x80255630 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x37), 0u64 as u8);
                let b_taken = n.r[14] != n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255658; return;
                } else {
                    cur_pc = 0x80255650;
                }
            }
            0x80255650 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255668; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80255658; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255658(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255658 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x80255674;
                } else {
                    cur_pc = 0x80255660;
                }
            }
            0x80255660 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x80255674;
                } else {
                    cur_pc = 0x80255668;
                }
            }
            0x80255668 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802557EC; return;
                } else {
                    cur_pc = 0x80255674;
                }
            }
            0x80255674 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF802F0000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0xDu64;
                if b_taken {
                    cur_pc = 0x802556A8;
                } else {
                    cur_pc = 0x80255688;
                }
            }
            0x80255688 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x10u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802557A0; return;
                } else {
                    cur_pc = 0x80255690;
                }
            }
            0x80255690 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3Bu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025575C; return;
                } else {
                    cur_pc = 0x80255698;
                }
            }
            0x80255698 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802557E4; return;
                } else {
                    cur_pc = 0x802556A0;
                }
            }
            0x802556A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802557EC; return;
                } else {
                    cur_pc = 0x802556A8;
                }
            }
            0x802556A8 => {
                cyc += 19;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[9] = 0xBB8u64;
                n.r[10] = 0x6A4u64;
                n.r[11] = 0x1068u64;
                n.r[12] = 0x1F4u64;
                n.r[8] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[25] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[25];
                n.r[5] = n.r[8];
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[6] = 0xE56u64;
                n.r[31] = 0xFFFFFFFF802556F4u64;
                n.r[7] = 0x8ECu64;
                n.cycles = cyc; n.pc = 0x802AC4C4; return;
            }
            0x802556F4 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255750; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802556FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802556fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802556FC => {
                cyc += 19;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[15] = 0x1068u64;
                n.r[24] = 0x1F4u64;
                n.r[25] = 0x1324u64;
                n.r[8] = 0x4B0u64;
                n.r[14] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[13] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[13];
                n.r[5] = n.r[14];
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[6] = 0xE56u64;
                n.r[31] = 0xFFFFFFFF80255748u64;
                n.r[7] = 0x8ECu64;
                n.cycles = cyc; n.pc = 0x802AC4C4; return;
            }
            0x80255748 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802557EC; return;
                } else {
                    cur_pc = 0x80255750;
                }
            }
            0x80255750 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802557EC; return;
                } else {
                    cur_pc = 0x8025575C;
                }
            }
            0x8025575C => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[1] = 0x40000u64;
                n.r[1] = n.r[1] | 0x6501u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802557EC; return;
                } else {
                    cur_pc = 0x80255778;
                }
            }
            0x80255778 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[1] = 0x30000u64;
                n.r[1] = n.r[1] | 0xE801u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802557EC; return;
                } else {
                    cur_pc = 0x80255794;
                }
            }
            0x80255794 => {
                cyc += 3;
                n.r[12] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[12] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802557EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802557A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802557a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802557A0 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[1] = 0x40000u64;
                n.r[1] = n.r[1] | 0x2681u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802557EC;
                } else {
                    cur_pc = 0x802557BC;
                }
            }
            0x802557BC => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[1] = 0x40000u64;
                n.r[1] = n.r[1] | 0x6501u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802557EC;
                } else {
                    cur_pc = 0x802557D8;
                }
            }
            0x802557D8 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x802557EC;
                } else {
                    cur_pc = 0x802557E4;
                }
            }
            0x802557E4 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[24] as u8);
                cur_pc = 0x802557EC;
            }
            0x802557EC => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802558B4; return;
                } else {
                    cur_pc = 0x802557F8;
                }
            }
            0x802557F8 => {
                cyc += 8;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4418));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x7478));
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(60, 0, 6, 8);
                let b_taken = n.fpu_cond();
                n.r[1] = 0x40610000u64;
                if b_taken {
                    cur_pc = 0x80255830;
                } else {
                    cur_pc = 0x80255818;
                }
            }
            0x80255818 => {
                cyc += 7;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(60, 0, 10, 6);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802558B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80255834; return;
                }
            }
            0x80255830 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x80255834; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255834(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255834 => {
                cyc += 13;
                n.w8((n.r[1] as u32).wrapping_add(0x441D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x441C), 0u64 as u8);
                n.r[1] = 0x43070000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x4418));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x4414));
                n.fpu_s(60, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802558A8;
                } else {
                    cur_pc = 0x80255868;
                }
            }
            0x80255868 => {
                cyc += 8;
                n.fpu_s(1, 4, 18, 16);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x7470));
                n.fpu_s(33, 8, 4, 0);
                n.fpu_d(60, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80255898;
                } else {
                    cur_pc = 0x80255888;
                }
            }
            0x80255888 => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x441C), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x802558B4;
                } else {
                    cur_pc = 0x80255898;
                }
            }
            0x80255898 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x441D), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x802558B4;
                } else {
                    cur_pc = 0x802558A8;
                }
            }
            0x802558A8 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x441C), n.r[10] as u8);
                cur_pc = 0x802558B4;
            }
            0x802558B4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802558c8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802558C8 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x1402u64;
                n.r[13] = 0x300000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFF100000u64;
                n.r[25] = n.r[25] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80255948; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255948(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255948 => {
                cyc += 33;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF7000000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FB0)) as i32 as i64 as u64;
                n.r[25] = 0x10000u64;
                n.r[25] = n.r[25] | 0x1u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF64F0000u64;
                n.r[24] = n.r[24] | 0xC3BCu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802559C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802559c8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802559C8 => {
                cyc += 12;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as i32) >> 3) as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[5] as u32, n.r[13] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802559f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802559F8 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[24] = 0xFFFFFFFFE9000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB8000000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[1] as u32);
                n.r[24] = n.lo;
                cur_pc = 0x80255A78;
            }
            0x80255A78 => {
                cyc += 10;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFB750)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 3) as i64 as u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (2910i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255AC0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80255AA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255aa0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255AA0 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF82BC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF82A0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8274)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80255AC0u64;
                n.r[7] = 0xE51u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80255AC0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80255AD0 => {
                cyc += 3;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                cur_pc = 0x80255AD8;
            }
            0x80255AD8 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x20u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A94), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A90), n.r[14] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x50B8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[6] = 0x32u64;
                n.r[31] = 0xFFFFFFFF80255B14u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x40));
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x80255B14 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5198)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80255B2Cu64;
                n.r[6] = 0x90u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x80255B2C => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80000000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255B48; return;
                } else {
                    cur_pc = 0x80255B40;
                }
            }
            0x80255B40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x10u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255B4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80255B48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255b48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255B48 => {
                cyc += 2;
                n.r[16] = 0x2u64;
                cur_pc = 0x80255B4C;
            }
            0x80255B4C => {
                cyc += 10;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x2D80)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[25] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5440)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x2000)) as i32 as i64 as u64;
                n.r[6] = 0xDu64;
                n.r[31] = 0xFFFFFFFF80255B74u64;
                n.r[7] = n.r[16];
                n.cycles = cyc; n.pc = 0x80270D20; return;
            }
            0x80255B74 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x53F8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x53D8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80255B8Cu64;
                n.r[6] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x80255B8C => {
                cyc += 10;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[8] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x53D8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x56D8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5440)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80255BB4u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80270E50; return;
            }
            0x80255BB4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80255BBCu64;
                n.cycles = cyc; n.pc = 0x8028A370; return;
            }
            0x80255BBC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80255BC4u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x80261588; return;
            }
            0x80255BC4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80255BD0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF82C4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80255BD0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80255BD8u64;
                n.r[4] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802D6550; return;
            }
            0x80255BD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80255BE0u64;
                n.r[4] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802D6550; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255be0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255BE0 => {
                cyc += 25;
                n.r[9] = 0xFFFFFFFF80000000u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & n.r[1];
                n.r[1] = 0x20000u64;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x5800u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8050)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & n.r[1];
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFED00)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8050)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & n.r[1];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80255C44u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FA8), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80284DB0; return;
            }
            0x80255C44 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80255C4Cu64;
                n.cycles = cyc; n.pc = 0x802D6710; return;
            }
            0x80255C4C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80255C54u64;
                n.cycles = cyc; n.pc = 0x8028FC10; return;
            }
            0x80255C54 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[9] = n.r[8] & 0x1u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80255C7C;
                } else {
                    cur_pc = 0x80255C64;
                }
            }
            0x80255C64 => {
                cyc += 6;
                n.r[10] = 0x8000000u64;
                n.r[11] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255CE0; return;
                } else {
                    cur_pc = 0x80255C7C;
                }
            }
            0x80255C7C => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x2430)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80255CA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80255C8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255c8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255C8C => {
                cyc += 6;
                n.r[14] = 0x800u64;
                n.r[15] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80255CE0;
                } else {
                    cur_pc = 0x80255CA4;
                }
            }
            0x80255CA4 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x242C)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80255CCC;
                } else {
                    cur_pc = 0x80255CB4;
                }
            }
            0x80255CB4 => {
                cyc += 6;
                n.r[24] = 0x400000u64;
                n.r[25] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80255CE0;
                } else {
                    cur_pc = 0x80255CCC;
                }
            }
            0x80255CCC => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x0u64;
                n.r[9] = 0x10u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                cur_pc = 0x80255CE0;
            }
            0x80255CE0 => {
                cyc += 3;
                n.r[10] = 0x1FFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                cur_pc = 0x80255CE8;
            }
            0x80255CE8 => {
                cyc += 14;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = 0x11220000u64;
                n.r[13] = 0x55660000u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x7788u64;
                n.r[12] = n.r[12] | 0x3344u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0xD80), n.r[12] as u32);
                let b_taken = (n.r[24] as i64) >= 0;
                n.w32((n.r[1] as u32).wrapping_add(0xD84), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80255CE8; return; }
                    cur_pc = 0x80255CE8;
                } else {
                    n.cycles = cyc; n.pc = 0x80255D20; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255d20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255D20 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80255D34 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[14] = 0x1FFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1F), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                cur_pc = 0x80255D48;
            }
            0x80255D48 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0xD80)) as i32 as i64 as u64;
                n.r[1] = 0x11220000u64;
                n.r[1] = n.r[1] | 0x3344u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[1];
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0xD84)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80255D84;
                } else {
                    cur_pc = 0x80255D74;
                }
            }
            0x80255D74 => {
                cyc += 4;
                n.r[1] = 0x55660000u64;
                n.r[1] = n.r[1] | 0x7788u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x80255D9C;
                } else {
                    cur_pc = 0x80255D84;
                }
            }
            0x80255D84 => {
                cyc += 6;
                n.r[25] = 0x1u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[25] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF82D4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80255D9Cu64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80255D9C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) < 0;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x80255DB8;
                } else {
                    cur_pc = 0x80255DAC;
                }
            }
            0x80255DAC => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80255D48; return; }
                    cur_pc = 0x80255D48;
                } else {
                    cur_pc = 0x80255DB8;
                }
            }
            0x80255DB8 => {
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

pub fn f_80255dc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255DC8 => {
                cyc += 3;
                n.r[14] = 0x790000u64;
                n.r[15] = 0x780000u64;
                cur_pc = 0x80255DD0;
            }
            0x80255DD0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7F40)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8000)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF80255DF0u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x80255DF0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80255E04u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261A44; return;
            }
            0x80255E04 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80255E10u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802D6710; return;
            }
            0x80255E10 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80000000u64;
                n.r[31] = 0xFFFFFFFF80255E1Cu64;
                n.r[5] = 0x400000u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            0x80255E1C => {
                cyc += 13;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x49F4), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F98), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F9C), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FA0), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7FA4), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80255E50u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7BD6), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x8026A8BC; return;
            }
            0x80255E50 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80255E58u64;
                n.cycles = cyc; n.pc = 0x8026A974; return;
            }
            0x80255E58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80255E60u64;
                n.cycles = cyc; n.pc = 0x8028AE88; return;
            }
            0x80255E60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80255E68u64;
                n.cycles = cyc; n.pc = 0x8028B720; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255e68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255E68 => {
                cyc += 13;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFF600)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0x780000u64;
                n.r[8] = 0x2u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F94), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7F40)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[7] = 0xAu64;
                n.r[31] = 0xFFFFFFFF80255E9Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x80255E9C => {
                cyc += 17;
                n.r[9] = 0x790000u64;
                n.r[10] = 0x780000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7F40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8000)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF600)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                n.r[7] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF82E4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80255EE0u64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80255EE0 => {
                cyc += 15;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7FA4)) as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F88), 0u32);
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[24] as u32, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80255F1Cu64;
                n.r[4] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802558C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255f1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255F1C => {
                cyc += 13;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[10] as u32, n.r[1] as u32);
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.r[11] = n.lo;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80255F50u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802559F8; return;
            }
            0x80255F50 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80040000u64;
                n.r[15] = n.r[15] | 0xB400u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80255F70u64;
                n.r[5] = 0x10u64;
                n.cycles = cyc; n.pc = 0x80257490; return;
            }
            0x80255F70 => {
                cyc += 19;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x196C), n.r[13] as u32);
                n.r[1] = 0xA000u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x706C)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[24] as u32);
                n.r[1] = 0x2u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256004; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80255FBC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80255fbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80255FBC => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0x1000u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256004; return;
                } else {
                    cur_pc = 0x80255FD8;
                }
            }
            0x80255FD8 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80256004; return;
                } else {
                    cur_pc = 0x80255FE0;
                }
            }
            0x80255FE0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80255FECu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8310)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80255FEC => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80256004; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

