// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802D9004 {
            if v_pc < 0x802D8814 {
                if v_pc < 0x802D8454 {
                    if v_pc < 0x802D81B0 {
                        if v_pc >= 0x802D8014 && v_pc <= 0x802D80A0 { f_802d8014(n); }
                        else                         if v_pc >= 0x802D80AC && v_pc <= 0x802D811C { f_802d80ac(n); }
                        else                         if v_pc >= 0x802D8130 && v_pc <= 0x802D8190 { f_802d8130(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D81B0 && v_pc <= 0x802D826C { f_802d81b0(n); }
                        else                         if v_pc >= 0x802D8274 && v_pc <= 0x802D8320 { f_802d8274(n); }
                        else                         if v_pc >= 0x802D8334 && v_pc <= 0x802D839C { f_802d8334(n); }
                        else                         if v_pc >= 0x802D83B4 && v_pc <= 0x802D8440 { f_802d83b4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D8630 {
                        if v_pc >= 0x802D8454 && v_pc <= 0x802D84EC { f_802d8454(n); }
                        else                         if v_pc >= 0x802D84FC && v_pc <= 0x802D857C { f_802d84fc(n); }
                        else                         if v_pc >= 0x802D8580 && v_pc <= 0x802D8620 { f_802d8580(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D8630 && v_pc <= 0x802D86C8 { f_802d8630(n); }
                        else                         if v_pc >= 0x802D86CC && v_pc <= 0x802D872C { f_802d86cc(n); }
                        else                         if v_pc >= 0x802D8730 && v_pc <= 0x802D87A0 { f_802d8730(n); }
                        else                         if v_pc >= 0x802D87A8 && v_pc <= 0x802D880C { f_802d87a8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802D8C60 {
                    if v_pc < 0x802D89D4 {
                        if v_pc >= 0x802D8814 && v_pc <= 0x802D889C { f_802d8814(n); }
                        else                         if v_pc >= 0x802D88A4 && v_pc <= 0x802D891C { f_802d88a4(n); }
                        else                         if v_pc >= 0x802D8920 && v_pc <= 0x802D89CC { f_802d8920(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D89D4 && v_pc <= 0x802D8A68 { f_802d89d4(n); }
                        else                         if v_pc >= 0x802D8A70 && v_pc <= 0x802D8B08 { f_802d8a70(n); }
                        else                         if v_pc >= 0x802D8B0C && v_pc <= 0x802D8B80 { f_802d8b0c(n); }
                        else                         if v_pc >= 0x802D8BB8 && v_pc <= 0x802D8C44 { f_802d8bb8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D8DD4 {
                        if v_pc >= 0x802D8C60 && v_pc <= 0x802D8CE0 { f_802d8c60(n); }
                        else                         if v_pc >= 0x802D8CF0 && v_pc <= 0x802D8D60 { f_802d8cf0(n); }
                        else                         if v_pc >= 0x802D8D68 && v_pc <= 0x802D8DCC { f_802d8d68(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D8DD4 && v_pc <= 0x802D8E5C { f_802d8dd4(n); }
                        else                         if v_pc >= 0x802D8E64 && v_pc <= 0x802D8EE8 { f_802d8e64(n); }
                        else                         if v_pc >= 0x802D8EF0 && v_pc <= 0x802D8F5C { f_802d8ef0(n); }
                        else                         if v_pc >= 0x802D8F64 && v_pc <= 0x802D8FE8 { f_802d8f64(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802D97C8 {
                if v_pc < 0x802D93F0 {
                    if v_pc < 0x802D918C {
                        if v_pc >= 0x802D9004 && v_pc <= 0x802D9054 { f_802d9004(n); }
                        else                         if v_pc >= 0x802D905C && v_pc <= 0x802D90E8 { f_802d905c(n); }
                        else                         if v_pc >= 0x802D90FC && v_pc <= 0x802D9184 { f_802d90fc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D918C && v_pc <= 0x802D91F8 { f_802d918c(n); }
                        else                         if v_pc >= 0x802D9210 && v_pc <= 0x802D9274 { f_802d9210(n); }
                        else                         if v_pc >= 0x802D92AC && v_pc <= 0x802D9324 { f_802d92ac(n); }
                        else                         if v_pc >= 0x802D9340 && v_pc <= 0x802D93E8 { f_802d9340(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D9570 {
                        if v_pc >= 0x802D93F0 && v_pc <= 0x802D947C { f_802d93f0(n); }
                        else                         if v_pc >= 0x802D9488 && v_pc <= 0x802D94F8 { f_802d9488(n); }
                        else                         if v_pc >= 0x802D9500 && v_pc <= 0x802D9560 { f_802d9500(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D9570 && v_pc <= 0x802D9604 { f_802d9570(n); }
                        else                         if v_pc >= 0x802D960C && v_pc <= 0x802D9630 { f_802d960c(n); }
                        else                         if v_pc >= 0x802D9670 && v_pc <= 0x802D9710 { f_802d9670(n); }
                        else                         if v_pc >= 0x802D971C && v_pc <= 0x802D97A4 { f_802d971c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802D9BF8 {
                    if v_pc < 0x802D998C {
                        if v_pc >= 0x802D97C8 && v_pc <= 0x802D987C { f_802d97c8(n); }
                        else                         if v_pc >= 0x802D9888 && v_pc <= 0x802D98D8 { f_802d9888(n); }
                        else                         if v_pc >= 0x802D98F8 && v_pc <= 0x802D9968 { f_802d98f8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D998C && v_pc <= 0x802D9A20 { f_802d998c(n); }
                        else                         if v_pc >= 0x802D9A30 && v_pc <= 0x802D9AD4 { f_802d9a30(n); }
                        else                         if v_pc >= 0x802D9ADC && v_pc <= 0x802D9B58 { f_802d9adc(n); }
                        else                         if v_pc >= 0x802D9B60 && v_pc <= 0x802D9BE0 { f_802d9b60(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D9E6C {
                        if v_pc >= 0x802D9BF8 && v_pc <= 0x802D9CA8 { f_802d9bf8(n); }
                        else                         if v_pc >= 0x802D9CB8 && v_pc <= 0x802D9D48 { f_802d9cb8(n); }
                        else                         if v_pc >= 0x802D9D58 && v_pc <= 0x802D9DEC { f_802d9d58(n); }
                        else                         if v_pc >= 0x802D9DFC && v_pc <= 0x802D9E48 { f_802d9dfc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D9E6C && v_pc <= 0x802D9EF4 { f_802d9e6c(n); }
                        else                         if v_pc >= 0x802D9EF8 && v_pc <= 0x802D9F7C { f_802d9ef8(n); }
                        else                         if v_pc >= 0x802D9F9C && v_pc <= 0x802D9FBC { f_802d9f9c(n); }
                        else                         if v_pc >= 0x802D9FF0 && v_pc <= 0x802D9FF0 { f_802d9ff0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802D8014 || nxt > 0x802D9FF0 { return; }
    }
}

pub fn f_802d8014(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8014 => {
                cyc += 4;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 6);
                cur_pc = 0x802D8020;
            }
            0x802D8020 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x24A8));
                n.fpu_s(33, 10, 16, 0);
                n.fpu_d(2, 8, 10, 18);
                n.fpu_d(3, 6, 4, 8);
                let j_tgt = n.r[31] as u32;
                n.fpu_d(32, 0, 6, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D803C => {
                cyc += 5;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r[5];
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[14] != 0u64;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D8058;
                } else {
                    cur_pc = 0x802D8050;
                }
            }
            0x802D8050 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8058 => {
                cyc += 4;
                n.r[6] = 0u64;
                n.r[10] = 0x10u64;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802D8064;
            }
            0x802D8064 => {
                cyc += 5;
                n.r[14] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[5] as u32) >> (n.r[6] as u32 & 31)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x1u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.r[15] = ((n.r[5] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D80B4; return;
                } else {
                    cur_pc = 0x802D8078;
                }
            }
            0x802D8078 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.r[8] = n.r32((n.r[7] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                    cur_pc = 0x802D80A0;
                } else {
                    cur_pc = 0x802D808C;
                }
            }
            0x802D808C => {
                cyc += 6;
                n.r[12] = n.r32((n.r[7] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0xB8), n.r[13] as u32);
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[7] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                cur_pc = 0x802D80A0;
            }
            0x802D80A0 => {
                cyc += 3;
                n.r[1] = if n.r[8] < n.r[3] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[15] = ((n.r[5] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D80B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D80AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d80ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D80AC => {
                cyc += 3;
                n.r[3] = n.r[8];
                n.r[15] = ((n.r[5] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                cur_pc = 0x802D80B4;
            }
            0x802D80B4 => {
                cyc += 3;
                n.r[24] = n.r[15] & 0x1u64;
                let b_taken = n.r[24] == 0u64;
                n.r[14] = ((n.r[6] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D80F8;
                } else {
                    cur_pc = 0x802D80C0;
                }
            }
            0x802D80C0 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.r[8] = n.r32((n.r[7] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                    cur_pc = 0x802D80E8;
                } else {
                    cur_pc = 0x802D80D4;
                }
            }
            0x802D80D4 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[7] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0xBC), n.r[13] as u32);
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[7] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                cur_pc = 0x802D80E8;
            }
            0x802D80E8 => {
                cyc += 3;
                n.r[1] = if n.r[8] < n.r[3] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[15] = ((n.r[5] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                    cur_pc = 0x802D80FC;
                } else {
                    cur_pc = 0x802D80F4;
                }
            }
            0x802D80F4 => {
                cyc += 2;
                n.r[3] = n.r[8];
                cur_pc = 0x802D80F8;
            }
            0x802D80F8 => {
                cyc += 2;
                n.r[15] = ((n.r[5] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                cur_pc = 0x802D80FC;
            }
            0x802D80FC => {
                cyc += 3;
                n.r[24] = n.r[15] & 0x1u64;
                let b_taken = n.r[24] == 0u64;
                n.r[14] = ((n.r[6] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8140; return;
                } else {
                    cur_pc = 0x802D8108;
                }
            }
            0x802D8108 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.r[8] = n.r32((n.r[7] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8130; return;
                } else {
                    cur_pc = 0x802D811C;
                }
            }
            0x802D811C => {
                cyc += 6;
                n.r[12] = n.r32((n.r[7] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0xC0), n.r[13] as u32);
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[7] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D8130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8130(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8130 => {
                cyc += 3;
                n.r[1] = if n.r[8] < n.r[3] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[15] = ((n.r[5] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                    cur_pc = 0x802D8144;
                } else {
                    cur_pc = 0x802D813C;
                }
            }
            0x802D813C => {
                cyc += 2;
                n.r[3] = n.r[8];
                cur_pc = 0x802D8140;
            }
            0x802D8140 => {
                cyc += 2;
                n.r[15] = ((n.r[5] as u32) >> (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                cur_pc = 0x802D8144;
            }
            0x802D8144 => {
                cyc += 3;
                n.r[24] = n.r[15] & 0x1u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.r[6] = ((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    cur_pc = 0x802D8188;
                } else {
                    cur_pc = 0x802D8150;
                }
            }
            0x802D8150 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.r[5] = n.r32((n.r[7] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                    cur_pc = 0x802D8174;
                } else {
                    cur_pc = 0x802D8164;
                }
            }
            0x802D8164 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[7] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0xC4), n.r[13] as u32);
                n.r[5] = n.r32((n.r[7] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                cur_pc = 0x802D8174;
            }
            0x802D8174 => {
                cyc += 3;
                n.r[1] = if n.r[5] < n.r[3] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[6] = ((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    cur_pc = 0x802D8188;
                } else {
                    cur_pc = 0x802D8180;
                }
            }
            0x802D8180 => {
                cyc += 3;
                n.r[3] = n.r[5];
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802D8188;
            }
            0x802D8188 => {
                cyc += 2;
                let b_taken = n.r[6] != n.r[10];
                if b_taken {
                    n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8064; return;
                } else {
                    cur_pc = 0x802D8190;
                }
            }
            0x802D8190 => {
                cyc += 5;
                n.w32((n.r[4] as u32).wrapping_add(0x14), 0u32);
                n.w32(n.r[9] as u32, n.r[3] as u32);
                n.r[2] = 0x1u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d81b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D81B0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0xDu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u16);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D81D4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D81D4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D81F0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0xFu64;
                n.w16((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u16);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D8210u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D8210 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8220 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[14] = n.r[5];
                n.r[15] = 0xAu64;
                n.w16((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u16);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D824Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D824C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8260 => {
                cyc += 3;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8278; return;
                } else {
                    cur_pc = 0x802D826C;
                }
            }
            0x802D826C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8274(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8274 => {
                cyc += 2;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x802D8278;
            }
            0x802D8278 => {
                cyc += 10;
                n.fpu_lwc1(8, (n.r[3] as u32).wrapping_add(0x8));
                n.fpu_mtc1(4, n.r[14] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_s(3, 10, 6, 8);
                n.fpu_s(13, 16, 10, 0);
                n.r[2] = n.fpu_mfc1(16);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D82A0 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[1] = 0xFF0000u64;
                n.r[25] = n.r[5] & n.r[1];
                n.r[10] = n.r[5] & 0xFF00u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0x7u64;
                n.r[15] = 0xFFu64;
                n.r[24] = 0x51u64;
                n.r[9] = ((n.r[25] as i32) >> 16) as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 8) as i64 as u64;
                n.r[12] = n.r[5];
                n.w16((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u16);
                n.w8((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x21), n.r[24] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x23), n.r[9] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x25), n.r[12] as u8);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D82F4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D82F4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8310 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r16((n.r[4] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8320 => {
                cyc += 5;
                n.r[3] = 0x10u64;
                n.r[14] = n.r[5] & 0xFu64;
                n.r[2] = ((n.r[3] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[3] == n.r[2];
                n.r[15] = ((n.r[5] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D833C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D8334; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8334(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8334 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[4] as u32, n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802D8340;
                } else {
                    cur_pc = 0x802D833C;
                }
            }
            0x802D833C => {
                cyc += 2;
                n.w32(n.r[4] as u32, n.r[5] as u32);
                cur_pc = 0x802D8340;
            }
            0x802D8340 => {
                cyc += 5;
                n.r[24] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0xC), 0u32);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8360 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8368 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8370 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[4] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8454; return;
                } else {
                    cur_pc = 0x802D837C;
                }
            }
            0x802D837C => {
                cyc += 5;
                n.r[15] = n.r16((n.r[4] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[9] = 0x1u64;
                n.w8((n.r[4] as u32).wrapping_add(0x3), n.r[9] as u8);
                let b_taken = (n.r[15] as i64) <= 0;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8454; return;
                } else {
                    cur_pc = 0x802D8390;
                }
            }
            0x802D8390 => {
                cyc += 4;
                n.r[3] = n.r[4];
                n.r[10] = 0x1u64;
                n.r[24] = n.r32((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802D839C;
            }
            0x802D839C => {
                cyc += 6;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0xE)) as u64;
                n.r[6] = n.r[25];
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.r[24] = n.r16((n.r[4] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8440; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D83B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d83b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D83B4 => {
                cyc += 14;
                n.r[15] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0xE), n.r[9] as u8);
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x9)) as u64;
                n.r[8] = n.r[24];
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.r[24] = n.r16((n.r[4] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                    cur_pc = 0x802D8440;
                } else {
                    cur_pc = 0x802D83EC;
                }
            }
            0x802D83EC => {
                cyc += 6;
                n.r[14] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[24] as u32).wrapping_add(0x8)) as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x9), n.r[9] as u8);
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[6] != 0u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802D8424;
                } else {
                    cur_pc = 0x802D8404;
                }
            }
            0x802D8404 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x10), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802D843C;
                } else {
                    cur_pc = 0x802D8418;
                }
            }
            0x802D8418 => {
                cyc += 3;
                n.r[14] = ((n.r[6] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802D843C;
                } else {
                    cur_pc = 0x802D8424;
                }
            }
            0x802D8424 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[6];
                if b_taken {
                    n.r[24] = n.r16((n.r[4] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                    cur_pc = 0x802D8440;
                } else {
                    cur_pc = 0x802D842C;
                }
            }
            0x802D842C => {
                cyc += 3;
                n.r[6] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                n.r[15] = ((n.r[6] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D843C;
                } else {
                    cur_pc = 0x802D8438;
                }
            }
            0x802D8438 => {
                cyc += 2;
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[15] as u32);
                cur_pc = 0x802D843C;
            }
            0x802D843C => {
                cyc += 2;
                n.r[24] = n.r16((n.r[4] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                cur_pc = 0x802D8440;
            }
            0x802D8440 => {
                cyc += 5;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[24] = n.r32((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D839C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D8454; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8454(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8454 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D845C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8464 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[14] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[1] = 0x4231u64;
                n.r[16] = n.r[4];
                let b_taken = n.r[14] != n.r[1];
                n.r[17] = n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8548; return;
                } else {
                    cur_pc = 0x802D8494;
                }
            }
            0x802D8494 => {
                cyc += 5;
                n.r[15] = n.r16((n.r[4] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[19] = 0u64;
                n.r[18] = n.r[4];
                let b_taken = (n.r[15] as i64) <= 0;
                n.r[20] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8548; return;
                } else {
                    cur_pc = 0x802D84A8;
                }
            }
            0x802D84A8 => {
                cyc += 2;
                n.r[24] = n.r32((n.r[18] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802D84AC;
            }
            0x802D84AC => {
                cyc += 3;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                n.w32((n.r[18] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8530; return;
                } else {
                    cur_pc = 0x802D84B8;
                }
            }
            0x802D84B8 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = n.r[25];
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.r[24] = n.r16((n.r[16] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8534; return;
                } else {
                    cur_pc = 0x802D84C8;
                }
            }
            0x802D84C8 => {
                cyc += 5;
                n.r[2] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x2), n.r[20] as u8);
                n.r[12] = 0u64;
                let b_taken = n.r[2] == 0u64;
                n.r[4] = ((n.r[2] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D84EC;
                } else {
                    cur_pc = 0x802D84DC;
                }
            }
            0x802D84DC => {
                cyc += 4;
                n.w32((n.r[25] as u32).wrapping_add(0x8), n.r[4] as u32);
                n.r[5] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D84ECu64;
                n.r[7] = n.r[17];
                n.cycles = cyc; n.pc = 0x802D8370; return;
            }
            0x802D84EC => {
                cyc += 4;
                n.r[24] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[11] = n.r[13];
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.r[24] = n.r16((n.r[16] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8534; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D84FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d84fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D84FC => {
                cyc += 2;
                n.r[25] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802D8500;
            }
            0x802D8500 => {
                cyc += 4;
                n.r[5] = n.r[16];
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0xC), n.r[4] as u32);
                if b_taken {
                    cur_pc = 0x802D8518;
                } else {
                    cur_pc = 0x802D8510;
                }
            }
            0x802D8510 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D8518u64;
                n.r[7] = n.r[17];
                n.cycles = cyc; n.pc = 0x802D8370; return;
            }
            0x802D8518 => {
                cyc += 6;
                n.r[15] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[25] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D8500; return; }
                    cur_pc = 0x802D8500;
                } else {
                    cur_pc = 0x802D8530;
                }
            }
            0x802D8530 => {
                cyc += 2;
                n.r[24] = n.r16((n.r[16] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                cur_pc = 0x802D8534;
            }
            0x802D8534 => {
                cyc += 5;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[19] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[24] = n.r32((n.r[18] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D84AC; return;
                } else {
                    cur_pc = 0x802D8548;
                }
            }
            0x802D8548 => {
                cyc += 8;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8568 => {
                cyc += 5;
                n.r[14] = n.r16((n.r[4] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[2] = 0u64;
                n.r[3] = n.r[4];
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D85A0; return;
                } else {
                    cur_pc = 0x802D857C;
                }
            }
            0x802D857C => {
                cyc += 2;
                n.r[15] = n.r32((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D8580; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8580(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8580 => {
                cyc += 8;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_sub(0x4), n.r[24] as u32);
                n.r[25] = n.r16((n.r[4] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[15] = n.r32((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D8580; return; }
                    cur_pc = 0x802D8580;
                } else {
                    cur_pc = 0x802D85A0;
                }
            }
            0x802D85A0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D85B0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[7] = n.r[4];
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    cur_pc = 0x802D8614;
                } else {
                    cur_pc = 0x802D85CC;
                }
            }
            0x802D85CC => {
                cyc += 4;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    cur_pc = 0x802D8614;
                } else {
                    cur_pc = 0x802D85DC;
                }
            }
            0x802D85DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D85E4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[7] as u32);
                n.cycles = cyc; n.pc = 0x802D803C; return;
            }
            0x802D85E4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D8610;
                } else {
                    cur_pc = 0x802D85EC;
                }
            }
            0x802D85EC => {
                cyc += 9;
                n.w16((n.r[29] as u32).wrapping_add(0x20), 0u64 as u16);
                n.r[15] = n.r32((n.r[7] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[7] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[24] as u32);
                n.r[6] = n.lo;
                n.r[31] = 0xFFFFFFFF802D8610u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D8610 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D8614;
            }
            0x802D8614 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8620 => {
                cyc += 4;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = 0x1E8u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.w32((n.r[4] as u32).wrapping_add(0x24), n.r[24] as u32);
                    n.cycles = cyc; n.pc = 0x802D864C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D8630; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8630(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8630 => {
                cyc += 6;
                n.fpu_lwc1(4, (n.r[2] as u32).wrapping_add(0x8));
                n.fpu_s(2, 6, 12, 4);
                n.fpu_s(13, 8, 6, 0);
                n.r[15] = n.fpu_mfc1(8);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[4] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8648 => {
                cyc += 2;
                n.w32((n.r[4] as u32).wrapping_add(0x24), n.r[24] as u32);
                cur_pc = 0x802D864C;
            }
            0x802D864C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8654 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D865C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = n.r8((n.r[5] as u32).wrapping_add(0x8)) as u64;
                n.r[1] = 0xFFu64;
                n.r[16] = 0u64;
                let b_taken = n.r[14] != n.r[1];
                n.r[19] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D881C; return;
                } else {
                    cur_pc = 0x802D8678;
                }
            }
            0x802D8678 => {
                cyc += 5;
                n.r[15] = n.r8((n.r[5] as u32).wrapping_add(0x9)) as u64;
                n.r[1] = 0x51u64;
                n.r[2] = ((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8820; return;
                } else {
                    cur_pc = 0x802D868C;
                }
            }
            0x802D868C => {
                cyc += 12;
                n.r[14] = n.r8((n.r[2] as u32).wrapping_add(0x8)) as u64;
                n.r[24] = n.r8((n.r[2] as u32).wrapping_add(0x7)) as u64;
                n.r[30] = n.r32((n.r[23] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[2] as u32).wrapping_add(0x9)) as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r[25] | n.r[15];
                n.r[3] = n.r[24] | n.r[14];
                n.fpu_mtc1(4, n.r[3] as u32);
                n.r[4] = n.r[23];
                n.r[31] = 0xFFFFFFFF802D86BCu64;
                n.fpu_w(32, 12, 4);
                n.cycles = cyc; n.pc = 0x802D8620; return;
            }
            0x802D86BC => {
                cyc += 3;
                n.r[17] = n.r32((n.r[23] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8738; return;
                } else {
                    cur_pc = 0x802D86C8;
                }
            }
            0x802D86C8 => {
                cyc += 2;
                n.r[20] = 0x15u64;
                n.cycles = cyc; n.pc = 0x802D86CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d86cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D86CC => {
                cyc += 5;
                n.r[15] = n.r16((n.r[17] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[18] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                let b_taken = n.r[20] != n.r[15];
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8730; return;
                } else {
                    cur_pc = 0x802D86E0;
                }
            }
            0x802D86E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D86E8u64;
                n.r[4] = n.r[17];
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802D86E8 => {
                cyc += 2;
                let b_taken = n.r[19] == 0u64;
                if b_taken {
                    n.w32(n.r[17] as u32, 0u32);
                    cur_pc = 0x802D8708;
                } else {
                    cur_pc = 0x802D86F0;
                }
            }
            0x802D86F0 => {
                cyc += 3;
                n.r[4] = n.r[17];
                n.r[31] = 0xFFFFFFFF802D86FCu64;
                n.r[5] = n.r[19];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D86FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D8710;
                } else {
                    cur_pc = 0x802D8704;
                }
            }
            0x802D8704 => {
                cyc += 2;
                n.w32(n.r[17] as u32, 0u32);
                cur_pc = 0x802D8708;
            }
            0x802D8708 => {
                cyc += 3;
                n.w32((n.r[17] as u32).wrapping_add(0x4), 0u32);
                n.r[19] = n.r[17];
                cur_pc = 0x802D8710;
            }
            0x802D8710 => {
                cyc += 2;
                let b_taken = n.r[18] == 0u64;
                n.r[3] = n.r[16];
                if b_taken {
                    cur_pc = 0x802D872C;
                } else {
                    cur_pc = 0x802D8718;
                }
            }
            0x802D8718 => {
                cyc += 6;
                n.r[2] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[18] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[18] as u32).wrapping_add(0x8), n.r[14] as u32);
                cur_pc = 0x802D872C;
            }
            0x802D872C => {
                cyc += 2;
                n.w32((n.r[17] as u32).wrapping_add(0x8), n.r[3] as u32);
                n.cycles = cyc; n.pc = 0x802D8730; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8730(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8730 => {
                cyc += 2;
                let b_taken = n.r[18] != 0u64;
                n.r[17] = n.r[18];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D86CC; return;
                } else {
                    cur_pc = 0x802D8738;
                }
            }
            0x802D8738 => {
                cyc += 2;
                let b_taken = n.r[19] == 0u64;
                n.r[17] = n.r[19];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D881C; return;
                } else {
                    cur_pc = 0x802D8740;
                }
            }
            0x802D8740 => {
                cyc += 4;
                n.r[20] = ((n.r[23] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[21] = ((n.r[20] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[22] = 0xFFFFFFFFFFFFFFF8u64;
                cur_pc = 0x802D874C;
            }
            0x802D874C => {
                cyc += 8;
                n.r[25] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[23] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[18] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.div(n.r[25] as i32, n.r[30] as i32);
                n.r[2] = n.lo;
                n.r[4] = 0x1u64;
                let b_taken = n.r[30] != 0u64;
                if b_taken {
                    cur_pc = 0x802D8770;
                } else {
                    cur_pc = 0x802D876C;
                }
            }
            0x802D876C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D876C); return;
            }
            0x802D8770 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[30] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802D8788;
                } else {
                    cur_pc = 0x802D877C;
                }
            }
            0x802D877C => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x802D8788;
                } else {
                    cur_pc = 0x802D8784;
                }
            }
            0x802D8784 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D8784); return;
            }
            0x802D8788 => {
                cyc += 6;
                n.multu(n.r[15] as u32, n.r[2] as u32);
                n.r[16] = n.r[21];
                n.r[24] = n.lo;
                n.w32((n.r[17] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802D87A0u64;
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            0x802D87A0 => {
                cyc += 2;
                let b_taken = n.r[20] == n.r[22];
                n.r[19] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D880C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D87A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d87a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D87A8 => {
                cyc += 2;
                n.r[4] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D87AC;
            }
            0x802D87AC => {
                cyc += 2;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.r[2] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    cur_pc = 0x802D87CC;
                } else {
                    cur_pc = 0x802D87B4;
                }
            }
            0x802D87B4 => {
                cyc += 3;
                n.r[4] = n.r[17];
                n.r[31] = 0xFFFFFFFF802D87C0u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D87C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D880C;
                } else {
                    cur_pc = 0x802D87C8;
                }
            }
            0x802D87C8 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802D87CC;
            }
            0x802D87CC => {
                cyc += 5;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r[4];
                n.r[1] = if (n.r[2] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[25] = ((n.r[2] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D87FC;
                } else {
                    cur_pc = 0x802D87E0;
                }
            }
            0x802D87E0 => {
                cyc += 5;
                n.r[14] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[4] = n.r[17];
                n.r[31] = 0xFFFFFFFF802D87F4u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D87F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D880C;
                } else {
                    cur_pc = 0x802D87FC;
                }
            }
            0x802D87FC => {
                cyc += 4;
                n.w32((n.r[17] as u32).wrapping_add(0x8), n.r[25] as u32);
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[4] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D87AC; return; }
                    cur_pc = 0x802D87AC;
                } else {
                    cur_pc = 0x802D880C;
                }
            }
            0x802D880C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D8814u64;
                n.r[4] = n.r[19];
                n.cycles = cyc; n.pc = 0x802D7660; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8814(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8814 => {
                cyc += 2;
                let b_taken = n.r[18] != 0u64;
                n.r[17] = n.r[18];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D874C; return;
                } else {
                    cur_pc = 0x802D881C;
                }
            }
            0x802D881C => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802D8820;
            }
            0x802D8820 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D882C => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.r[22] = n.r8((n.r[8] as u32).wrapping_add(0x8)) as u64;
                n.r[20] = n.r8((n.r[8] as u32).wrapping_add(0x9)) as u64;
                n.r[17] = n.r8((n.r[8] as u32).wrapping_add(0xA)) as u64;
                n.r[3] = n.r[22] & 0xF0u64;
                n.r[15] = ((n.r[3] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x61u64 { 1 } else { 0 };
                n.r[14] = n.r[22] & 0xFu64;
                let b_taken = n.r[1] == 0u64;
                n.r[22] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9044; return;
                } else {
                    cur_pc = 0x802D8858;
                }
            }
            0x802D8858 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x24A0)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8870 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.r[4] = n.r[18];
                    n.cycles = cyc; n.pc = 0x802D8C14; return;
                } else {
                    cur_pc = 0x802D8878;
                }
            }
            0x802D8878 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[18] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[4] = n.r[18];
                let b_taken = n.r[24] != n.r[1];
                n.r[5] = n.r[20] & 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9044; return;
                } else {
                    cur_pc = 0x802D888C;
                }
            }
            0x802D888C => {
                cyc += 4;
                n.r[6] = n.r[17] & 0xFFu64;
                n.r[7] = n.r[22] & 0xFFu64;
                n.r[31] = 0xFFFFFFFF802D889Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DE570; return;
            }
            0x802D889C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[23] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9044; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D88A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d88a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D88A4 => {
                cyc += 12;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[30] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = n.r[18];
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x8)) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x76), 0u64 as u16);
                n.w8((n.r[29] as u32).wrapping_add(0x78), 0u64 as u8);
                n.r[5] = n.r[20] & 0xFFu64;
                n.r[6] = n.r[17] & 0xFFu64;
                n.r[7] = n.r[22] & 0xFFu64;
                n.r[31] = 0xFFFFFFFF802D88D4u64;
                n.w16((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u16);
                n.cycles = cyc; n.pc = 0x802DE500; return;
            }
            0x802D88D4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[16] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9044; return;
                } else {
                    cur_pc = 0x802D88DC;
                }
            }
            0x802D88DC => {
                cyc += 5;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802D88F0u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D70A8; return;
            }
            0x802D88F0 => {
                cyc += 9;
                n.w32((n.r[16] as u32).wrapping_add(0x20), n.r[23] as u32);
                n.w8((n.r[16] as u32).wrapping_add(0x34), 0u64 as u8);
                n.r[24] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[21] = 0x2u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0xB)) as u64;
                n.r[1] = if (n.r[14] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.w8((n.r[16] as u32).wrapping_add(0x35), 0u64 as u8);
                    n.cycles = cyc; n.pc = 0x802D8920; return;
                } else {
                    cur_pc = 0x802D8914;
                }
            }
            0x802D8914 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[16] as u32).wrapping_add(0x35), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8920; return;
                } else {
                    cur_pc = 0x802D891C;
                }
            }
            0x802D891C => {
                cyc += 2;
                n.w8((n.r[16] as u32).wrapping_add(0x35), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802D8920; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8920(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8920 => {
                cyc += 13;
                n.r[2] = n.r32((n.r[23] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.r[14] = n.r8((n.r[2] as u32).wrapping_add(0x5)) as i8 as i64 as u64;
                n.r[24] = ((n.r[20] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D8954u64;
                n.r[4] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7610; return;
            }
            0x802D8954 => {
                cyc += 19;
                n.fpu_swc1(0, (n.r[16] as u32).wrapping_add(0x28));
                n.r[25] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0xC)) as u64;
                n.w8((n.r[16] as u32).wrapping_add(0x30), n.r[14] as u8);
                n.r[24] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.w8((n.r[16] as u32).wrapping_add(0x37), 0u64 as u8);
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[24] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x64));
                n.r[6] = n.r8((n.r[17] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.r[24] = n.fpu_cfc1(31);
                    n.cycles = cyc; n.pc = 0x802D8A04; return;
                } else {
                    cur_pc = 0x802D89A0;
                }
            }
            0x802D89A0 => {
                cyc += 3;
                n.r[2] = n.r32((n.r[18] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[24] = n.fpu_cfc1(31);
                    n.cycles = cyc; n.pc = 0x802D8A04; return;
                } else {
                    cur_pc = 0x802D89AC;
                }
            }
            0x802D89AC => {
                cyc += 8;
                n.r[25] = n.r8((n.r[17] as u32).wrapping_add(0x6)) as u64;
                n.r[7] = n.r8((n.r[17] as u32).wrapping_add(0x5)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[14] = n.r8((n.r[17] as u32).wrapping_add(0x7)) as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let j_tgt = n.r[2] as u32;
                n.r[31] = 0xFFFFFFFF802D89CCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D89CC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = 0x16u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8A00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D89D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d89d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D89D4 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[16] as u32);
                n.r[4] = ((n.r[18] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[6] = n.r[2];
                n.r[31] = 0xFFFFFFFF802D89F4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D89F4 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x37)) as u64;
                n.r[14] = n.r[25] | 0x1u64;
                n.w8((n.r[16] as u32).wrapping_add(0x37), n.r[14] as u8);
                cur_pc = 0x802D8A00;
            }
            0x802D8A00 => {
                cyc += 2;
                n.r[24] = n.fpu_cfc1(31);
                cur_pc = 0x802D8A04;
            }
            0x802D8A04 => {
                cyc += 10;
                n.r[15] = 0x1u64;
                n.fpu_ctc1(31, n.r[15] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x64));
                n.r[1] = 0x4F000000u64;
                n.fpu_s(36, 8, 6, 0);
                n.r[15] = n.fpu_cfc1(31);
                n.r[15] = n.r[15] & 0x78u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.r[15] = n.fpu_mfc1(8);
                    n.cycles = cyc; n.pc = 0x802D8A74; return;
                } else {
                    cur_pc = 0x802D8A2C;
                }
            }
            0x802D8A2C => {
                cyc += 11;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[15] = 0x1u64;
                n.fpu_s(1, 8, 6, 8);
                n.fpu_ctc1(31, n.r[15] as u32);
                n.fpu_s(36, 8, 8, 0);
                n.r[15] = n.fpu_cfc1(31);
                n.r[15] = n.r[15] & 0x78u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802D8A68;
                } else {
                    cur_pc = 0x802D8A58;
                }
            }
            0x802D8A58 => {
                cyc += 4;
                n.r[15] = n.fpu_mfc1(8);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = n.r[15] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8A80; return;
                } else {
                    cur_pc = 0x802D8A68;
                }
            }
            0x802D8A68 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8A80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D8A70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8a70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8A70 => {
                cyc += 2;
                n.r[15] = n.fpu_mfc1(8);
                cur_pc = 0x802D8A74;
            }
            0x802D8A74 => {
                cyc += 3;
                let b_taken = (n.r[15] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8A68; return;
                } else {
                    cur_pc = 0x802D8A80;
                }
            }
            0x802D8A80 => {
                cyc += 9;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.w8((n.r[16] as u32).wrapping_add(0x36), n.r[15] as u8);
                n.fpu_ctc1(31, n.r[24] as u32);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x64));
                n.r[6] = n.r8((n.r[17] as u32).wrapping_add(0x8)) as u64;
                n.r[21] = ((n.r[18] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x64));
                    n.cycles = cyc; n.pc = 0x802D8B0C; return;
                } else {
                    cur_pc = 0x802D8AA4;
                }
            }
            0x802D8AA4 => {
                cyc += 3;
                n.r[2] = n.r32((n.r[18] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x64));
                    n.cycles = cyc; n.pc = 0x802D8B0C; return;
                } else {
                    cur_pc = 0x802D8AB0;
                }
            }
            0x802D8AB0 => {
                cyc += 8;
                n.r[25] = n.r8((n.r[17] as u32).wrapping_add(0xA)) as u64;
                n.r[7] = n.r8((n.r[17] as u32).wrapping_add(0x9)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[14] = n.r8((n.r[17] as u32).wrapping_add(0xB)) as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let j_tgt = n.r[2] as u32;
                n.r[31] = 0xFFFFFFFF802D8AD0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D8AD0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = 0x17u64;
                if b_taken {
                    cur_pc = 0x802D8B08;
                } else {
                    cur_pc = 0x802D8AD8;
                }
            }
            0x802D8AD8 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[16] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x98), n.r[22] as u8);
                n.r[4] = n.r[21];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[6] = n.r[2];
                n.r[31] = 0xFFFFFFFF802D8AFCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D8AFC => {
                cyc += 4;
                n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x37)) as u64;
                n.r[14] = n.r[25] | 0x2u64;
                n.w8((n.r[16] as u32).wrapping_add(0x37), n.r[14] as u8);
                cur_pc = 0x802D8B08;
            }
            0x802D8B08 => {
                cyc += 2;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x64));
                n.cycles = cyc; n.pc = 0x802D8B0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8b0c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8B0C => {
                cyc += 14;
                n.fpu_lwc1(8, (n.r[16] as u32).wrapping_add(0x28));
                n.r[4] = n.r[16];
                n.fpu_swc1(4, (n.r[16] as u32).wrapping_add(0x2C));
                n.r[24] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[16] as u32).wrapping_add(0x2C));
                n.r[5] = n.r[18];
                n.r[2] = ((n.r[24] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[2] as u32).wrapping_add(0xC));
                n.r[17] = n.r8((n.r[2] as u32).wrapping_add(0xA)) as u64;
                n.fpu_s(2, 10, 6, 8);
                n.fpu_s(2, 20, 10, 4);
                n.r[31] = 0xFFFFFFFF802D8B44u64;
                n.cycles = cyc; n.pc = 0x802DE444; return;
            }
            0x802D8B44 => {
                cyc += 4;
                n.r[30] = n.r[2] & 0xFFu64;
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D8B54u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802D8B54 => {
                cyc += 11;
                n.r[15] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[19] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[7] = n.fpu_mfc1(20);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[30] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[2] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D8B80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[19] as u32);
                n.cycles = cyc; n.pc = 0x802DF7B0; return;
            }
            0x802D8B80 => {
                cyc += 14;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = 0x6u64;
                n.w16((n.r[29] as u32).wrapping_add(0x8C), n.r[25] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[14] as u32);
                n.r[24] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[4] = n.r[21];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[24] as u32).wrapping_add(0xD)) as u64;
                n.r[6] = n.r[19];
                n.w8((n.r[29] as u32).wrapping_add(0x98), n.r[15] as u8);
                n.r[25] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D8BB8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8bb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8BB8 => {
                cyc += 7;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[15] = 0x15u64;
                n.r[25] = n.r[22] | 0x80u64;
                n.r[24] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8BD4;
                }
            }
            0x802D8BD4 => {
                cyc += 13;
                n.w16((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u16);
                n.w8((n.r[29] as u32).wrapping_add(0x94), n.r[25] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x95), n.r[20] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x96), 0u64 as u8);
                n.r[24] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[18] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = n.r[21];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.multu(n.r[14] as u32, n.r[24] as u32);
                n.r[19] = n.lo;
                n.r[6] = n.r[19];
                n.r[31] = 0xFFFFFFFF802D8C08u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D8C08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8C10;
                }
            }
            0x802D8C10 => {
                cyc += 2;
                n.r[4] = n.r[18];
                cur_pc = 0x802D8C14;
            }
            0x802D8C14 => {
                cyc += 3;
                n.r[5] = n.r[20] & 0xFFu64;
                n.r[31] = 0xFFFFFFFF802D8C20u64;
                n.r[6] = n.r[22] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x802DE48C; return;
            }
            0x802D8C20 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[16] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9044; return;
                } else {
                    cur_pc = 0x802D8C28;
                }
            }
            0x802D8C28 => {
                cyc += 5;
                n.r[15] = n.r8((n.r[2] as u32).wrapping_add(0x35)) as u64;
                n.r[22] = 0x2u64;
                n.r[25] = 0x4u64;
                let b_taken = n.r[22] != n.r[15];
                n.r[4] = n.r[18];
                if b_taken {
                    cur_pc = 0x802D8C44;
                } else {
                    cur_pc = 0x802D8C3C;
                }
            }
            0x802D8C3C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[2] as u32).wrapping_add(0x35), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9044; return;
                } else {
                    cur_pc = 0x802D8C44;
                }
            }
            0x802D8C44 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[30] = 0x3u64;
                n.w8((n.r[16] as u32).wrapping_add(0x35), n.r[30] as u8);
                n.r[24] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D8C60u64;
                n.r[6] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE0AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8c60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8C60 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8C68;
                }
            }
            0x802D8C68 => {
                cyc += 4;
                n.r[4] = n.r[18];
                n.r[5] = n.r[20] & 0xFFu64;
                n.r[31] = 0xFFFFFFFF802D8C78u64;
                n.r[6] = n.r[22] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x802DE48C; return;
            }
            0x802D8C78 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[16] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9044; return;
                } else {
                    cur_pc = 0x802D8C80;
                }
            }
            0x802D8C80 => {
                cyc += 4;
                n.w8((n.r[2] as u32).wrapping_add(0x33), n.r[17] as u8);
                n.r[4] = n.r[2];
                n.r[31] = 0xFFFFFFFF802D8C90u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802D8C90 => {
                cyc += 6;
                n.r[17] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[17] as i32) >> 16) as i64 as u64;
                n.r[17] = n.r[15];
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D8CA8u64;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE000; return;
            }
            0x802D8CA8 => {
                cyc += 7;
                n.r[6] = ((n.r[17] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[6] = n.r[25];
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D8CC4u64;
                n.r[7] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802D8CC4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8CCC;
                }
            }
            0x802D8CCC => {
                cyc += 3;
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8CD8;
                }
            }
            0x802D8CD8 => {
                cyc += 3;
                n.r[19] = n.r[22];
                n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802D8CE0;
            }
            0x802D8CE0 => {
                cyc += 4;
                n.r[4] = n.r[16];
                n.r[5] = n.r[18];
                let b_taken = n.r[19] != n.r[14];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8D30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D8CF0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8cf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8CF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D8CF8u64;
                n.w8((n.r[16] as u32).wrapping_add(0x33), n.r[20] as u8);
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802D8CF8 => {
                cyc += 6;
                n.r[17] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[17] as i32) >> 16) as i64 as u64;
                n.r[17] = n.r[24];
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D8D10u64;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE000; return;
            }
            0x802D8D10 => {
                cyc += 7;
                n.r[6] = ((n.r[17] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[6] = n.r[15];
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D8D2Cu64;
                n.r[7] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802D8D2C => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D8D30;
            }
            0x802D8D30 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    n.cycles = cyc; n.pc = 0x802D8CE0; return;
                } else {
                    cur_pc = 0x802D8D38;
                }
            }
            0x802D8D38 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8D40;
                }
            }
            0x802D8D40 => {
                cyc += 3;
                n.r[1] = 0x7u64;
                let b_taken = n.r[20] == n.r[1];
                n.r[2] = n.r[20];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8DD4; return;
                } else {
                    cur_pc = 0x802D8D4C;
                }
            }
            0x802D8D4C => {
                cyc += 3;
                n.r[1] = 0xAu64;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x10u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8D78; return;
                } else {
                    cur_pc = 0x802D8D58;
                }
            }
            0x802D8D58 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x40u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8E64; return;
                } else {
                    cur_pc = 0x802D8D60;
                }
            }
            0x802D8D60 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x5Bu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8E78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D8D68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8d68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8D68 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8F2C; return;
                } else {
                    cur_pc = 0x802D8D70;
                }
            }
            0x802D8D70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8D78;
                }
            }
            0x802D8D78 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x7), n.r[17] as u8);
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8D94;
                }
            }
            0x802D8D94 => {
                cyc += 3;
                n.r[19] = n.r[22];
                n.r[15] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802D8D9C;
            }
            0x802D8D9C => {
                cyc += 3;
                n.r[4] = n.r[16];
                let b_taken = n.r[19] != n.r[15];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802D8DC4;
                } else {
                    cur_pc = 0x802D8DA8;
                }
            }
            0x802D8DA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D8DB0u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802DE444; return;
            }
            0x802D8DB0 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D8DC0u64;
                n.r[6] = n.r[2] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x802D7320; return;
            }
            0x802D8DC0 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D8DC4;
            }
            0x802D8DC4 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[15] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D8D9C; return; }
                    cur_pc = 0x802D8D9C;
                } else {
                    cur_pc = 0x802D8DCC;
                }
            }
            0x802D8DCC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D8DD4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8dd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8DD4 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x9), n.r[17] as u8);
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8DF0;
                }
            }
            0x802D8DF0 => {
                cyc += 4;
                n.r[19] = n.r[22];
                n.r[20] = 0x3u64;
                n.r[15] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802D8DFC;
            }
            0x802D8DFC => {
                cyc += 2;
                let b_taken = n.r[19] != n.r[15];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802D8E54;
                } else {
                    cur_pc = 0x802D8E04;
                }
            }
            0x802D8E04 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x34)) as u64;
                n.r[4] = n.r[16];
                let b_taken = n.r[20] == n.r[25];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802D8E54;
                } else {
                    cur_pc = 0x802D8E14;
                }
            }
            0x802D8E14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D8E1Cu64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802D8E1C => {
                cyc += 6;
                n.r[17] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[17] as i32) >> 16) as i64 as u64;
                n.r[17] = n.r[14];
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D8E34u64;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE000; return;
            }
            0x802D8E34 => {
                cyc += 7;
                n.r[6] = ((n.r[17] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[6] = n.r[24];
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D8E50u64;
                n.r[7] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802D8E50 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D8E54;
            }
            0x802D8E54 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[15] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D8DFC; return; }
                    cur_pc = 0x802D8DFC;
                } else {
                    cur_pc = 0x802D8E5C;
                }
            }
            0x802D8E5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D8E64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8e64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8E64 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[14] as u32).wrapping_add(0x8), n.r[17] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9044; return;
                } else {
                    cur_pc = 0x802D8E78;
                }
            }
            0x802D8E78 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0xB), n.r[17] as u8);
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8E94;
                }
            }
            0x802D8E94 => {
                cyc += 8;
                n.r[19] = n.r[22];
                n.r[22] = 0x2u64;
                n.r[30] = 0x3u64;
                n.r[23] = 0x4u64;
                n.r[21] = 0x2u64;
                n.r[20] = 0x3u64;
                n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802D8EB0;
            }
            0x802D8EB0 => {
                cyc += 2;
                let b_taken = n.r[19] != n.r[14];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8F18; return;
                } else {
                    cur_pc = 0x802D8EB8;
                }
            }
            0x802D8EB8 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x35)) as u64;
                n.r[1] = if (n.r[17] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[20] == n.r[2];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8F18; return;
                } else {
                    cur_pc = 0x802D8EC8;
                }
            }
            0x802D8EC8 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802D8EE0;
                } else {
                    cur_pc = 0x802D8ED0;
                }
            }
            0x802D8ED0 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8F18; return;
                } else {
                    cur_pc = 0x802D8ED8;
                }
            }
            0x802D8ED8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[16] as u32).wrapping_add(0x35), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8F14; return;
                } else {
                    cur_pc = 0x802D8EE0;
                }
            }
            0x802D8EE0 => {
                cyc += 2;
                let b_taken = n.r[22] != n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8EF0; return;
                } else {
                    cur_pc = 0x802D8EE8;
                }
            }
            0x802D8EE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[16] as u32).wrapping_add(0x35), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D8F14; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D8EF0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8ef0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8EF0 => {
                cyc += 2;
                let b_taken = n.r[23] != n.r[2];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802D8F18;
                } else {
                    cur_pc = 0x802D8EF8;
                }
            }
            0x802D8EF8 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w8((n.r[16] as u32).wrapping_add(0x35), n.r[30] as u8);
                n.r[4] = n.r[18];
                n.r[15] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D8F14u64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE0AC; return;
            }
            0x802D8F14 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D8F18;
            }
            0x802D8F18 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    n.cycles = cyc; n.pc = 0x802D8EB0; return;
                } else {
                    cur_pc = 0x802D8F20;
                }
            }
            0x802D8F20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8F28;
                }
            }
            0x802D8F28 => {
                cyc += 2;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                cur_pc = 0x802D8F2C;
            }
            0x802D8F2C => {
                cyc += 6;
                n.r[14] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0xA), n.r[17] as u8);
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8F44;
                }
            }
            0x802D8F44 => {
                cyc += 3;
                n.r[19] = n.r[22];
                n.r[15] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802D8F4C;
            }
            0x802D8F4C => {
                cyc += 4;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r[17] & 0xFFu64;
                let b_taken = n.r[19] != n.r[15];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D8F68; return;
                } else {
                    cur_pc = 0x802D8F5C;
                }
            }
            0x802D8F5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D8F64u64;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7440; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d8f64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D8F64 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D8F68;
            }
            0x802D8F68 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[15] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    n.cycles = cyc; n.pc = 0x802D8F4C; return;
                } else {
                    cur_pc = 0x802D8F70;
                }
            }
            0x802D8F70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8F78;
                }
            }
            0x802D8F78 => {
                cyc += 9;
                n.r[2] = n.r32((n.r[18] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[20] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = n.r[18];
                n.r[25] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[6] = n.r[22];
                n.r[24] = ((n.r[2] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[20] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8F9C;
                }
            }
            0x802D8F9C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D8FA4u64;
                n.r[5] = n.r32((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDE70; return;
            }
            0x802D8FA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    cur_pc = 0x802D8FAC;
                }
            }
            0x802D8FAC => {
                cyc += 11;
                n.r[15] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[30] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[17] as u32) << 7) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0xFFFFE000)) as i32 as i64 as u64;
                n.multu(n.r[14] as u32, n.r[25] as u32);
                n.r[4] = n.lo;
                let b_taken = (n.r[4] as i64) >= 0;
                n.r[24] = ((n.r[4] as i32) >> 13) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D8FE0;
                } else {
                    cur_pc = 0x802D8FD8;
                }
            }
            0x802D8FD8 => {
                cyc += 3;
                n.r[1] = ((n.r[4] as u32).wrapping_add(0x1FFF)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 13) as i64 as u64;
                cur_pc = 0x802D8FE0;
            }
            0x802D8FE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D8FE8u64;
                n.r[4] = n.r[24];
                n.cycles = cyc; n.pc = 0x802D7610; return;
            }
            0x802D8FE8 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_s(6, 20, 0, 0);
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[14] as u32).wrapping_add(0xC));
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9048; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D9004; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9004(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9004 => {
                cyc += 3;
                n.r[19] = n.r[22];
                n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802D900C;
            }
            0x802D900C => {
                cyc += 2;
                let b_taken = n.r[19] != n.r[25];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802D903C;
                } else {
                    cur_pc = 0x802D9014;
                }
            }
            0x802D9014 => {
                cyc += 9;
                n.fpu_lwc1(6, (n.r[16] as u32).wrapping_add(0x28));
                n.fpu_lwc1(10, (n.r[16] as u32).wrapping_add(0x2C));
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 6, 20);
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 8, 10);
                n.r[6] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802D9038u64;
                n.cycles = cyc; n.pc = 0x802D73B0; return;
            }
            0x802D9038 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D903C;
            }
            0x802D903C => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D900C; return; }
                    cur_pc = 0x802D900C;
                } else {
                    cur_pc = 0x802D9044;
                }
            }
            0x802D9044 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x802D9048;
            }
            0x802D9048 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9054 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d905c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D905C => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[18] as u32);
                n.r[14] = ((n.r[4] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[18] = n.r[4];
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[30] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x18));
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[21] = ((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                cur_pc = 0x802D909C;
            }
            0x802D909C => {
                cyc += 4;
                n.r[15] = n.r16((n.r[18] as u32).wrapping_add(0x38)) as u64;
                n.r[1] = if n.r[15] < 0x18u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D961C; return;
                } else {
                    cur_pc = 0x802D90AC;
                }
            }
            0x802D90AC => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x231C)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D90C0 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.r[4] = n.r[21];
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D90CC;
                }
            }
            0x802D90CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D90D4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7954; return;
            }
            0x802D90D4 => {
                cyc += 5;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x58)) as i16 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0x14u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D961C; return;
                } else {
                    cur_pc = 0x802D90E8;
                }
            }
            0x802D90E8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[1] as u32).wrapping_sub(0x22BC)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d90fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D90FC => {
                cyc += 4;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[18] as u32);
                n.r[31] = 0xFFFFFFFF802D910Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[21] as u32);
                n.cycles = cyc; n.pc = 0x802D882C; return;
            }
            0x802D910C => {
                cyc += 4;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D911Cu64;
                n.r[4] = n.r[18];
                n.cycles = cyc; n.pc = 0x802D85B0; return;
            }
            0x802D911C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D9124;
                }
            }
            0x802D9124 => {
                cyc += 5;
                n.r[23] = n.r[18];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[18] as u32);
                n.r[31] = 0xFFFFFFFF802D9138u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[21] as u32);
                n.cycles = cyc; n.pc = 0x802D865C; return;
            }
            0x802D9138 => {
                cyc += 4;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D9148u64;
                n.r[4] = n.r[18];
                n.cycles = cyc; n.pc = 0x802D85B0; return;
            }
            0x802D9148 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D9150;
                }
            }
            0x802D9150 => {
                cyc += 9;
                n.r[14] = 0x2u64;
                n.w32((n.r[18] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[15] = 0x10u64;
                n.r[6] = 0x7FFF0000u64;
                n.w16((n.r[29] as u32).wrapping_add(0x58), n.r[15] as u16);
                n.r[6] = n.r[6] | 0xFFFFu64;
                n.r[4] = n.r[21];
                n.r[31] = 0xFFFFFFFF802D9174u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D9174 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D917C;
                }
            }
            0x802D917C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D9184u64;
                n.r[4] = n.r[18];
                n.cycles = cyc; n.pc = 0x802D85B0; return;
            }
            0x802D9184 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D918C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d918c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D918C => {
                cyc += 6;
                n.r[24] = 0x9u64;
                n.w16((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u16);
                n.r[6] = n.r32((n.r[18] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r[21];
                n.r[31] = 0xFFFFFFFF802D91A4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D91A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D91AC;
                }
            }
            0x802D91AC => {
                cyc += 4;
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D91BCu64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D74E0; return;
            }
            0x802D91BC => {
                cyc += 3;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D91C8u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D7560; return;
            }
            0x802D91C8 => {
                cyc += 5;
                n.r[17] = n.r32((n.r[16] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = n.r[18];
                n.r[25] = n.r8((n.r[17] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.r[4] = n.r[18];
                    cur_pc = 0x802D91E8;
                } else {
                    cur_pc = 0x802D91DC;
                }
            }
            0x802D91DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D91E4u64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x802DF4B0; return;
            }
            0x802D91E4 => {
                cyc += 2;
                n.r[4] = n.r[18];
                cur_pc = 0x802D91E8;
            }
            0x802D91E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D91F0u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DE280; return;
            }
            0x802D91F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D91F8;
                }
            }
            0x802D91F8 => {
                cyc += 6;
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = 0x1u64;
                n.r[17] = n.r32((n.r[16] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[17] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.r[19] = n.r32((n.r[18] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9218; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D9210; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9210(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9210 => {
                cyc += 3;
                n.w8((n.r[17] as u32).wrapping_add(0x34), n.r[15] as u8);
                n.r[19] = n.r32((n.r[18] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                cur_pc = 0x802D9218;
            }
            0x802D9218 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = n.r[17];
                n.r[5] = n.r[18];
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.w32((n.r[17] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[14] = n.r8((n.r[18] as u32).wrapping_add(0x44)) as u64;
                n.r[31] = 0xFFFFFFFF802D9238u64;
                n.w8((n.r[17] as u32).wrapping_add(0x30), n.r[14] as u8);
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802D9238 => {
                cyc += 7;
                n.r[6] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[6] = n.r[15];
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D9254u64;
                n.r[7] = n.r[19];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802D9254 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D925C;
                }
            }
            0x802D925C => {
                cyc += 6;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[18] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D9274u64;
                n.r[4] = n.r[20];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9274 => {
                cyc += 14;
                n.r[24] = n.fpu_cfc1(31);
                n.r[14] = 0x1u64;
                n.fpu_ctc1(31, n.r[14] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x78));
                n.r[19] = n.r[2];
                n.r[1] = 0x4F000000u64;
                n.fpu_s(36, 6, 4, 0);
                n.r[4] = n.r[17];
                n.r[5] = n.r[18];
                n.r[14] = n.fpu_cfc1(31);
                n.r[14] = n.r[14] & 0x78u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[14] = n.fpu_mfc1(6);
                    n.cycles = cyc; n.pc = 0x802D92F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D92AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d92ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D92AC => {
                cyc += 11;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[14] = 0x1u64;
                n.fpu_s(1, 6, 4, 6);
                n.fpu_ctc1(31, n.r[14] as u32);
                n.fpu_s(36, 6, 6, 0);
                n.r[14] = n.fpu_cfc1(31);
                n.r[14] = n.r[14] & 0x78u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802D92E8;
                } else {
                    cur_pc = 0x802D92D8;
                }
            }
            0x802D92D8 => {
                cyc += 4;
                n.r[14] = n.fpu_mfc1(6);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = n.r[14] | n.r[1];
                if b_taken {
                    cur_pc = 0x802D9300;
                } else {
                    cur_pc = 0x802D92E8;
                }
            }
            0x802D92E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802D9300;
                } else {
                    cur_pc = 0x802D92F0;
                }
            }
            0x802D92F0 => {
                cyc += 2;
                n.r[14] = n.fpu_mfc1(6);
                cur_pc = 0x802D92F4;
            }
            0x802D92F4 => {
                cyc += 3;
                let b_taken = (n.r[14] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D92E8; return; }
                    cur_pc = 0x802D92E8;
                } else {
                    cur_pc = 0x802D9300;
                }
            }
            0x802D9300 => {
                cyc += 3;
                n.fpu_ctc1(31, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802D930Cu64;
                n.w8((n.r[17] as u32).wrapping_add(0x36), n.r[14] as u8);
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802D930C => {
                cyc += 6;
                n.r[16] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[16] as i32) >> 16) as i64 as u64;
                n.r[16] = n.r[15];
                n.r[4] = n.r[17];
                n.r[31] = 0xFFFFFFFF802D9324u64;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE000; return;
            }
            0x802D9324 => {
                cyc += 7;
                n.r[6] = ((n.r[16] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[6] = n.r[25];
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D9340u64;
                n.r[7] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9340(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9340 => {
                cyc += 8;
                n.r[24] = 0x16u64;
                n.w16((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[20] as u32);
                n.r[4] = n.r[21];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D9360u64;
                n.r[6] = n.r[19];
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D9360 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D9368;
                }
            }
            0x802D9368 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[18] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[18] as u32).wrapping_add(0x44)) as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D9384u64;
                n.r[4] = n.r[20];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9384 => {
                cyc += 16;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x78));
                n.fpu_lwc1(4, (n.r[17] as u32).wrapping_add(0x28));
                n.r[15] = ((n.r[16] as u32) << 4) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[17] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(6, (n.r[17] as u32).wrapping_add(0x2C));
                n.r[14] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[19] = n.r[2];
                n.fpu_s(2, 8, 4, 6);
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[24] as u32).wrapping_add(0xC));
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 10, 8);
                n.r[6] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802D93C4u64;
                n.cycles = cyc; n.pc = 0x802D73B0; return;
            }
            0x802D93C4 => {
                cyc += 9;
                n.r[25] = 0x17u64;
                n.w16((n.r[29] as u32).wrapping_add(0x8C), n.r[25] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[20] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x98), n.r[16] as u8);
                n.r[4] = n.r[21];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D93E8u64;
                n.r[6] = n.r[19];
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D93E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D93F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d93f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D93F0 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[18] as u32);
                n.r[31] = 0xFFFFFFFF802D9400u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[21] as u32);
                n.cycles = cyc; n.pc = 0x802D882C; return;
            }
            0x802D9400 => {
                cyc += 3;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D961C; return;
                } else {
                    cur_pc = 0x802D940C;
                }
            }
            0x802D940C => {
                cyc += 5;
                n.r[23] = n.r[18];
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[18] as u32);
                n.r[31] = 0xFFFFFFFF802D9420u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[21] as u32);
                n.cycles = cyc; n.pc = 0x802D865C; return;
            }
            0x802D9420 => {
                cyc += 3;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D961C; return;
                } else {
                    cur_pc = 0x802D942C;
                }
            }
            0x802D942C => {
                cyc += 4;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[18] as u32).wrapping_add(0x3C)) as i16 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.w16((n.r[18] as u32).wrapping_add(0x32), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D961C; return;
                } else {
                    cur_pc = 0x802D943C;
                }
            }
            0x802D943C => {
                cyc += 2;
                n.r[4] = n.r[17];
                cur_pc = 0x802D9440;
            }
            0x802D9440 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D9448u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802D9448 => {
                cyc += 6;
                n.r[16] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[16] as i32) >> 16) as i64 as u64;
                n.r[16] = n.r[15];
                n.r[4] = n.r[17];
                n.r[31] = 0xFFFFFFFF802D9460u64;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE000; return;
            }
            0x802D9460 => {
                cyc += 7;
                n.r[6] = ((n.r[16] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[6] = n.r[24];
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D947Cu64;
                n.r[7] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802D947C => {
                cyc += 3;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    n.r[4] = n.r[17];
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D9440; return; }
                    cur_pc = 0x802D9440;
                } else {
                    n.cycles = cyc; n.pc = 0x802D9488; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9488(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9488 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D9490;
                }
            }
            0x802D9490 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[14] = 0x1u64;
                let b_taken = n.r[25] == n.r[1];
                n.r[4] = n.r[18];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D961C; return;
                } else {
                    cur_pc = 0x802D94A4;
                }
            }
            0x802D94A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D94ACu64;
                n.w32((n.r[18] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802D85B0; return;
            }
            0x802D94AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D94B4;
                }
            }
            0x802D94B4 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[18] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.r[4] = n.r[21];
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D94C4;
                }
            }
            0x802D94C4 => {
                cyc += 3;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.r[16] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9518; return;
                } else {
                    cur_pc = 0x802D94D0;
                }
            }
            0x802D94D0 => {
                cyc += 3;
                n.r[5] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D94DCu64;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D74E0; return;
            }
            0x802D94DC => {
                cyc += 3;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D94E8u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D7560; return;
            }
            0x802D94E8 => {
                cyc += 4;
                n.r[24] = n.r8((n.r[17] as u32).wrapping_add(0x37)) as u64;
                n.r[4] = n.r[18];
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.r[4] = n.r[18];
                    n.cycles = cyc; n.pc = 0x802D9504; return;
                } else {
                    cur_pc = 0x802D94F8;
                }
            }
            0x802D94F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D9500u64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x802DF4B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9500(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9500 => {
                cyc += 2;
                n.r[4] = n.r[18];
                cur_pc = 0x802D9504;
            }
            0x802D9504 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D950Cu64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DE280; return;
            }
            0x802D950C => {
                cyc += 3;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    n.r[16] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D94D0; return;
                } else {
                    cur_pc = 0x802D9518;
                }
            }
            0x802D9518 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D961C; return;
                } else {
                    cur_pc = 0x802D9520;
                }
            }
            0x802D9520 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[4] = n.r[21];
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.r[4] = n.r[21];
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D9534;
                }
            }
            0x802D9534 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D953Cu64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x802D6B70; return;
            }
            0x802D953C => {
                cyc += 3;
                n.r[4] = n.r[21];
                n.r[31] = 0xFFFFFFFF802D9548u64;
                n.r[5] = 0x15u64;
                n.cycles = cyc; n.pc = 0x802D6B70; return;
            }
            0x802D9548 => {
                cyc += 3;
                n.r[4] = n.r[21];
                n.r[31] = 0xFFFFFFFF802D9554u64;
                n.r[5] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802D6B70; return;
            }
            0x802D9554 => {
                cyc += 3;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.r[16] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9590; return;
                } else {
                    cur_pc = 0x802D9560;
                }
            }
            0x802D9560 => {
                cyc += 4;
                n.r[5] = n.r[16];
                n.r[4] = n.r[18];
                n.r[31] = 0xFFFFFFFF802D9570u64;
                n.r[6] = 0xC350u64;
                n.cycles = cyc; n.pc = 0x802DE1D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9570(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9570 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[4] = n.r[18];
                if b_taken {
                    cur_pc = 0x802D9584;
                } else {
                    cur_pc = 0x802D9578;
                }
            }
            0x802D9578 => {
                cyc += 3;
                n.r[5] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D9584u64;
                n.r[6] = 0xC350u64;
                n.cycles = cyc; n.pc = 0x802DE0AC; return;
            }
            0x802D9584 => {
                cyc += 3;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    n.r[16] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9560; return;
                } else {
                    cur_pc = 0x802D9590;
                }
            }
            0x802D9590 => {
                cyc += 9;
                n.r[14] = 0x2u64;
                n.w32((n.r[18] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[15] = 0x10u64;
                n.r[6] = 0x7FFF0000u64;
                n.w16((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u16);
                n.r[6] = n.r[6] | 0xFFFFu64;
                n.r[4] = n.r[21];
                n.r[31] = 0xFFFFFFFF802D95B4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D95B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D95BC;
                }
            }
            0x802D95BC => {
                cyc += 7;
                n.r[16] = n.r8((n.r[18] as u32).wrapping_add(0x3C)) as u64;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[18] as u32).wrapping_add(0x3D)) as u64;
                n.r[14] = ((n.r[16] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[15] as u32).wrapping_add(0x8), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D961C; return;
                } else {
                    cur_pc = 0x802D95D8;
                }
            }
            0x802D95D8 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r[18];
                n.w32((n.r[18] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF802D95F0u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_sub(0x226C));
                n.cycles = cyc; n.pc = 0x802D8620; return;
            }
            0x802D95F0 => {
                cyc += 3;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.r[4] = n.r[21];
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    cur_pc = 0x802D95FC;
                }
            }
            0x802D95FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D9604u64;
                n.r[4] = n.r[18];
                n.cycles = cyc; n.pc = 0x802DDF44; return;
            }
            0x802D9604 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9620; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D960C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d960c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D960C => {
                cyc += 4;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = n.r[18];
                n.r[31] = 0xFFFFFFFF802D961Cu64;
                n.w32((n.r[18] as u32).wrapping_add(0x20), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802DDF44; return;
            }
            0x802D961C => {
                cyc += 2;
                n.r[4] = n.r[21];
                cur_pc = 0x802D9620;
            }
            0x802D9620 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D9628u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6DB0; return;
            }
            0x802D9628 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D909C; return;
                } else {
                    cur_pc = 0x802D9630;
                }
            }
            0x802D9630 => {
                cyc += 16;
                n.r[14] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[18] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9670(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9670 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[16] as u32);
                n.r[6] = n.r32((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x18), 0u32);
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                n.r[15] = 0xFFu64;
                n.r[24] = 0x1E8u64;
                n.r[25] = 0x7FFFu64;
                n.r[8] = 0x3E80u64;
                n.w16((n.r[4] as u32).wrapping_add(0x30), n.r[15] as u16);
                n.w32((n.r[4] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x2C), 0u32);
                n.w16((n.r[4] as u32).wrapping_add(0x32), n.r[25] as u16);
                n.w32((n.r[4] as u32).wrapping_add(0x5C), n.r[8] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[9] = n.r32((n.r[5] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[12] = 0x9u64;
                n.r[17] = n.r[5];
                n.w32((n.r[4] as u32).wrapping_add(0x70), n.r[9] as u32);
                n.r[10] = n.r32((n.r[5] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[16] = n.r[4];
                n.r[14] = 0x10u64;
                n.w32((n.r[4] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.r[11] = n.r32((n.r[5] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x38), n.r[12] as u16);
                n.w32((n.r[4] as u32).wrapping_add(0x78), n.r[11] as u32);
                cur_pc = 0x802D96F0;
            }
            0x802D96F0 => {
                cyc += 8;
                n.r[13] = n.r8((n.r[5] as u32).wrapping_add(0x8)) as u64;
                n.r[5] = 0u64;
                n.w8((n.r[4] as u32).wrapping_add(0x34), n.r[13] as u8);
                n.r[7] = n.r8((n.r[17] as u32).wrapping_add(0x8)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF802D9710u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[6] as u32);
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802D9710 => {
                cyc += 3;
                n.w32((n.r[16] as u32).wrapping_add(0x60), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF802D971Cu64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DF5B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d971c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D971C => {
                cyc += 7;
                n.r[7] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[15] = 0x38u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802D9738u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802D9738 => {
                cyc += 6;
                n.w32((n.r[16] as u32).wrapping_add(0x6C), 0u32);
                n.r[24] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                let b_taken = (n.r[24] as i64) <= 0;
                n.r[9] = 0x1Cu64;
                if b_taken {
                    cur_pc = 0x802D9778;
                } else {
                    cur_pc = 0x802D9750;
                }
            }
            0x802D9750 => {
                cyc += 3;
                n.r[3] = n.r[2];
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                cur_pc = 0x802D9758;
            }
            0x802D9758 => {
                cyc += 8;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[25] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x6C), n.r[3] as u32);
                n.r[8] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D9758; return; }
                    cur_pc = 0x802D9758;
                } else {
                    cur_pc = 0x802D9778;
                }
            }
            0x802D9778 => {
                cyc += 7;
                n.w32((n.r[16] as u32).wrapping_add(0x64), 0u32);
                n.w32((n.r[16] as u32).wrapping_add(0x68), 0u32);
                n.r[7] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D9794u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802D9794 => {
                cyc += 4;
                n.r[4] = ((n.r[16] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = n.r[2];
                n.r[31] = 0xFFFFFFFF802D97A4u64;
                n.r[6] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6E3C; return;
            }
            0x802D97A4 => {
                cyc += 9;
                n.r[10] = 0xFFFFFFFF802E0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF905C)) as i32 as i64 as u64;
                n.w32(n.r[16] as u32, 0u32);
                n.w32((n.r[16] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x4), n.r[16] as u32);
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D97C8u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6F70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d97c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D97C8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D97E0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0xEu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u16);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D9804u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802D9804 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9820 => {
                cyc += 3;
                n.r[2] = n.cop0_r32(9, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9830 => {
                cyc += 7;
                n.r[14] = n.r[4] & 0xFFFFu64;
                n.r[15] = ((n.r[14] as u32) >> 4) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFFFu64;
                n.r[25] = n.r[24] & 0x400u64;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                let b_taken = n.r[25] == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    cur_pc = 0x802D9868;
                } else {
                    cur_pc = 0x802D984C;
                }
            }
            0x802D984C => {
                cyc += 7;
                n.r[8] = n.r[24] & 0x3FFu64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF80300000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = n.r16((n.r[3] as u32).wrapping_add(0x6DCE)) as i16 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D987C;
                } else {
                    cur_pc = 0x802D9868;
                }
            }
            0x802D9868 => {
                cyc += 6;
                n.r[11] = n.r[2] & 0x3FFu64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF80300000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = n.r16((n.r[3] as u32).wrapping_add(0x65D0)) as i16 as i64 as u64;
                cur_pc = 0x802D987C;
            }
            0x802D987C => {
                cyc += 3;
                n.r[13] = n.r[2] & 0x800u64;
                let b_taken = n.r[13] == 0u64;
                n.r[2] = n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9898; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D9888; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9888(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9888 => {
                cyc += 4;
                n.r[2] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9898 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D98A0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[5] = n.r[4];
                n.r[4] = ((n.r[5] as u32).wrapping_add(0x4000)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = n.r[4] & 0xFFFFu64;
                n.r[31] = 0xFFFFFFFF802D98C0u64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x802D9830; return;
            }
            0x802D98C0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D98D0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80000000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                cur_pc = 0x802D98D8;
            }
            0x802D98D8 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x6DD0)) as i32 as i64 as u64;
                n.r[5] = 0x60u64;
                n.r[31] = 0xFFFFFFFF802D98F8u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6E38), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802DB7B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d98f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D98F8 => {
                cyc += 18;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x6DD0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6E30), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6E34), n.r[24] as u32);
                n.r[25] = 0x1u64;
                n.w16((n.r[15] as u32).wrapping_add(0x32), n.r[25] as u16);
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6E30)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2), n.r[8] as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x6E38)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802D9968;
                } else {
                    cur_pc = 0x802D9940;
                }
            }
            0x802D9940 => {
                cyc += 10;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x77F0)) as i32 as i64 as u64;
                n.r[13] = 0x2E60000u64;
                n.r[13] = n.r[13] | 0xD354u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x8), n.r[11] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6E3C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D998C; return;
                } else {
                    cur_pc = 0x802D9968;
                }
            }
            0x802D9968 => {
                cyc += 10;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7840)) as i32 as i64 as u64;
                n.r[25] = 0x2E60000u64;
                n.r[25] = n.r[25] | 0x25Cu64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x6E3C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802D998C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d998c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D998C => {
                cyc += 14;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[15] = 0x20u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.w16(n.r[8] as u32, n.r[15] as u16);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFA4400000u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0xBu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802D99D8;
                } else {
                    cur_pc = 0x802D99C4;
                }
            }
            0x802D99C4 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFFA4400000u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0xBu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D99C4; return; }
                    cur_pc = 0x802D99C4;
                } else {
                    cur_pc = 0x802D99D8;
                }
            }
            0x802D99D8 => {
                cyc += 3;
                n.r[25] = 0xFFFFFFFFA4400000u64;
                n.r[31] = 0xFFFFFFFF802D99E4u64;
                n.w32(n.r[25] as u32, 0u32);
                n.cycles = cyc; n.pc = 0x802DF8A0; return;
            }
            0x802D99E4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9A00 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6E3C)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[4] as u32);
                cur_pc = 0x802D9A0C;
            }
            0x802D9A0C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[14] as u32);
                n.fpu_w(32, 10, 8);
                let b_taken = (n.r[4] as i64) >= 0;
                n.fpu_w(32, 6, 4);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9A30; return;
                } else {
                    cur_pc = 0x802D9A20;
                }
            }
            0x802D9A20 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 16);
                n.cycles = cyc; n.pc = 0x802D9A30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9a30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9A30 => {
                cyc += 15;
                n.fpu_s(3, 18, 6, 10);
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[5] = 0x1u64;
                n.fpu_s(0, 12, 18, 4);
                n.r[15] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[5] as u32);
                n.fpu_s(36, 8, 12, 0);
                n.r[5] = n.fpu_cfc1(31);
                n.r[1] = n.r[5] & 0x4u64;
                n.r[5] = n.r[5] & 0x78u64;
                let b_taken = n.r[5] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    cur_pc = 0x802D9AB4;
                } else {
                    cur_pc = 0x802D9A6C;
                }
            }
            0x802D9A6C => {
                cyc += 12;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[5] = 0x1u64;
                n.fpu_s(1, 8, 12, 8);
                n.fpu_ctc1(31, n.r[5] as u32);
                n.fpu_s(36, 8, 8, 0);
                n.r[5] = n.fpu_cfc1(31);
                n.r[1] = n.r[5] & 0x4u64;
                n.r[5] = n.r[5] & 0x78u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802D9AAC;
                } else {
                    cur_pc = 0x802D9A9C;
                }
            }
            0x802D9A9C => {
                cyc += 4;
                n.r[5] = n.fpu_mfc1(8);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = n.r[5] | n.r[1];
                if b_taken {
                    cur_pc = 0x802D9AC4;
                } else {
                    cur_pc = 0x802D9AAC;
                }
            }
            0x802D9AAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802D9AC4;
                } else {
                    cur_pc = 0x802D9AB4;
                }
            }
            0x802D9AB4 => {
                cyc += 4;
                n.r[5] = n.fpu_mfc1(8);
                let b_taken = (n.r[5] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D9AAC; return; }
                    cur_pc = 0x802D9AAC;
                } else {
                    cur_pc = 0x802D9AC4;
                }
            }
            0x802D9AC4 => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[15] as u32);
                n.r[1] = if n.r[5] < 0x84u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9ADC; return;
                } else {
                    cur_pc = 0x802D9AD4;
                }
            }
            0x802D9AD4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9B58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D9ADC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9adc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9ADC => {
                cyc += 8;
                n.r[1] = 0x42u64;
                n.divu(n.r[5] as u32, n.r[1] as u32);
                n.r[6] = n.lo;
                n.r[24] = n.r[6] & 0xFFu64;
                n.r[6] = n.r[24];
                n.r[1] = if (n.r[6] as i64) < (17i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802D9B00;
                } else {
                    cur_pc = 0x802D9AFC;
                }
            }
            0x802D9AFC => {
                cyc += 2;
                n.r[6] = 0x10u64;
                cur_pc = 0x802D9B00;
            }
            0x802D9B00 => {
                cyc += 15;
                n.r[25] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFA4500000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[9] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFA4500000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[11] = 0x1u64;
                n.r[12] = 0xFFFFFFFFA4500000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6E3C)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[5] as i32);
                n.r[2] = n.lo;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802D9B40;
                } else {
                    cur_pc = 0x802D9B3C;
                }
            }
            0x802D9B3C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D9B3C); return;
            }
            0x802D9B40 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[5] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802D9B58;
                } else {
                    cur_pc = 0x802D9B4C;
                }
            }
            0x802D9B4C => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x802D9B58;
                } else {
                    cur_pc = 0x802D9B54;
                }
            }
            0x802D9B54 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D9B54); return;
            }
            0x802D9B58 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9b60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9B60 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x6E40)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                let b_taken = n.r[15] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802D9B8C;
                } else {
                    cur_pc = 0x802D9B84;
                }
            }
            0x802D9B84 => {
                cyc += 3;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0xFFFFE000)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                cur_pc = 0x802D9B8C;
            }
            0x802D9B8C => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0x2000u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x3FFFu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802D9BB8;
                } else {
                    cur_pc = 0x802D9BA8;
                }
            }
            0x802D9BA8 => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6E40), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x802D9BC0;
                } else {
                    cur_pc = 0x802D9BB8;
                }
            }
            0x802D9BB8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6E40), 0u64 as u8);
                cur_pc = 0x802D9BC0;
            }
            0x802D9BC0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D9BC8u64;
                n.cycles = cyc; n.pc = 0x802DFC00; return;
            }
            0x802D9BC8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802D9BD8;
                } else {
                    cur_pc = 0x802D9BD0;
                }
            }
            0x802D9BD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9BF8; return;
                } else {
                    cur_pc = 0x802D9BD8;
                }
            }
            0x802D9BD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D9BE0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802D9BE0 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFFA4500000u64;
                n.w32(n.r[12] as u32, n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFA4500000u64;
                n.r[2] = 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802D9BF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9bf8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9BF8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9C10 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4500000u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9C20 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9C28 => {
                cyc += 22;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_mtc1(8, n.r[14] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x2260));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFFFFFFFF0u64;
                n.fpu_w(32, 10, 8);
                n.fpu_s(2, 16, 6, 10);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(3, 8, 18, 4);
                n.fpu_d(0, 10, 8, 6);
                n.fpu_d(32, 0, 10, 0);
                n.fpu_s(13, 16, 0, 0);
                n.r[2] = n.fpu_mfc1(16);
                n.r[24] = n.r[2] & n.r[1];
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[24];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9C80 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802D9C98u64;
                n.r[4] = n.r[5];
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802D9C98 => {
                cyc += 4;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D9CA8u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D9CA8 => {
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

pub fn f_802d9cb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9CB8 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[16] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r[4];
                n.r[18] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    cur_pc = 0x802D9D04;
                } else {
                    cur_pc = 0x802D9CE0;
                }
            }
            0x802D9CE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D9CE8u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802D9CE8 => {
                cyc += 3;
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802D9CF4u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802D9CF4 => {
                cyc += 3;
                n.r[16] = n.r32((n.r[17] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D9CE0; return; }
                    cur_pc = 0x802D9CE0;
                } else {
                    cur_pc = 0x802D9D00;
                }
            }
            0x802D9D00 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x802D9D04;
            }
            0x802D9D04 => {
                cyc += 5;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9D18 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[2] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[14] as u32);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[2] as u32).wrapping_add(0x2C), n.r[4] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9D30 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                n.r[3] = 0u64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9D58; return;
                } else {
                    cur_pc = 0x802D9D48;
                }
            }
            0x802D9D48 => {
                cyc += 5;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[3] = n.r[4];
                n.w32((n.r[2] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.w32(n.r[4] as u32, 0u32);
                n.cycles = cyc; n.pc = 0x802D9D58; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9d58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9D58 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[3];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9D60 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9D68 => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[17] as u32);
                n.r[17] = 0xFFFFFFFF80300000u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[16] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x18));
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[5] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0xAA), 0u64 as u16);
                n.r[15] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[19] = n.r[7];
                n.r[20] = n.r[4];
                let b_taken = n.r[15] != 0u64;
                n.r[21] = n.r[6];
                if b_taken {
                    cur_pc = 0x802D9DCC;
                } else {
                    cur_pc = 0x802D9DC0;
                }
            }
            0x802D9DC0 => {
                cyc += 3;
                n.w32(n.r[5] as u32, 0u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9FBC; return;
                } else {
                    cur_pc = 0x802D9DCC;
                }
            }
            0x802D9DCC => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), 0u32);
                n.r[2] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[3] = 0x7FFF0000u64;
                n.r[3] = n.r[3] | 0xFFFFu64;
                let b_taken = n.r[2] == 0u64;
                n.r[18] = 0xFFFFFFFFFFFFFFF0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9E18; return;
                } else {
                    cur_pc = 0x802D9DE4;
                }
            }
            0x802D9DE4 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802D9DEC;
            }
            0x802D9DEC => {
                cyc += 4;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9E10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D9DFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9dfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9DFC => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[2] as u32);
                n.r[9] = n.r32((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[3] = ((n.r[9] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D9E10;
            }
            0x802D9E10 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.r[25] = n.r32((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9DEC; return;
                } else {
                    cur_pc = 0x802D9E18;
                }
            }
            0x802D9E18 => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = ((n.r[2] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[19] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[17] as u32).wrapping_add(0x1C), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9F10; return;
                } else {
                    cur_pc = 0x802D9E34;
                }
            }
            0x802D9E34 => {
                cyc += 6;
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(23, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_mtc1(22, 0u32);
                n.fpu_ldc1(20, (n.r[1] as u32).wrapping_sub(0x2258));
                cur_pc = 0x802D9E48;
            }
            0x802D9E48 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[17] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = 0x7FFF0000u64;
                n.r[16] = n.r[16] | 0xFFFFu64;
                n.r[13] = n.r[12] & n.r[18];
                n.w32((n.r[17] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D9E6Cu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9e6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9E6C => {
                cyc += 21;
                n.r[24] = n.r32((n.r[17] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[24] as u32);
                n.fpu_w(32, 6, 4);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 8);
                n.fpu_s(2, 16, 6, 10);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(3, 4, 18, 20);
                n.fpu_d(0, 8, 4, 22);
                n.fpu_d(32, 0, 8, 0);
                n.fpu_s(13, 6, 0, 0);
                n.r[2] = n.fpu_mfc1(6);
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), 0u32);
                n.r[3] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802D9EF8; return;
                } else {
                    cur_pc = 0x802D9EC0;
                }
            }
            0x802D9EC0 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802D9EC8;
            }
            0x802D9EC8 => {
                cyc += 4;
                n.r[12] = ((n.r[11] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[16] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802D9EEC;
                } else {
                    cur_pc = 0x802D9ED8;
                }
            }
            0x802D9ED8 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[3] as u32);
                n.r[13] = n.r32((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = ((n.r[13] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D9EEC;
            }
            0x802D9EEC => {
                cyc += 2;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.r[11] = n.r32((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D9EC8; return; }
                    cur_pc = 0x802D9EC8;
                } else {
                    cur_pc = 0x802D9EF4;
                }
            }
            0x802D9EF4 => {
                cyc += 2;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D9EF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9ef8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9EF8 => {
                cyc += 6;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[15] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = ((n.r[2] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[19] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[17] as u32).wrapping_add(0x1C), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9E48; return;
                } else {
                    cur_pc = 0x802D9F10;
                }
            }
            0x802D9F10 => {
                cyc += 2;
                let b_taken = (n.r[19] as i64) <= 0;
                n.r[23] = ((n.r[29] as u32).wrapping_add(0xAA)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D9F9C; return;
                } else {
                    cur_pc = 0x802D9F18;
                }
            }
            0x802D9F18 => {
                cyc += 2;
                n.r[22] = 0x7000000u64;
                cur_pc = 0x802D9F1C;
            }
            0x802D9F1C => {
                cyc += 5;
                n.r[2] = n.r32((n.r[17] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[16] = n.r[19];
                n.r[1] = if (n.r[2] as i64) < (n.r[19] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802D9F38;
                } else {
                    cur_pc = 0x802D9F30;
                }
            }
            0x802D9F30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[2];
                if b_taken {
                    cur_pc = 0x802D9F38;
                } else {
                    cur_pc = 0x802D9F38;
                }
            }
            0x802D9F38 => {
                cyc += 9;
                n.w32(n.r[20] as u32, n.r[22] as u32);
                n.w32((n.r[20] as u32).wrapping_add(0x4), 0u32);
                n.r[18] = n.r32((n.r[17] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = 0x6u64;
                n.r[6] = n.r[21];
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r[18];
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D9F5Cu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9F5C => {
                cyc += 8;
                n.r[7] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[20] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r[18];
                n.r[5] = n.r[23];
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802D9F7Cu64;
                n.r[6] = n.r[16];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D9F7C => {
                cyc += 8;
                n.r[10] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[20] = n.r[2];
                n.r[21] = ((n.r[21] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[19] as i64) > 0;
                n.w32((n.r[17] as u32).wrapping_add(0x20), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802D9F1C; return; }
                    cur_pc = 0x802D9F1C;
                } else {
                    n.cycles = cyc; n.pc = 0x802D9F9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9f9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9F9C => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[4] = n.r[17];
                n.r[12] = ((n.r[20] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D9FB8u64;
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802D9CB8; return;
            }
            0x802D9FB8 => {
                cyc += 2;
                n.r[2] = n.r[20];
                cur_pc = 0x802D9FBC;
            }
            0x802D9FBC => {
                cyc += 13;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x20));
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d9ff0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D9FF0 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[30] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.r[23] = n.r32((n.r[5] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, 0u32);
                n.r[14] = n.r32((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[5] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = 0xA0u64;
                n.w32((n.r[4] as u32).wrapping_add(0x48), n.r[24] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.r[25] = n.r32((n.r[5] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[22] = n.r[4];
                n.r[30] = n.r[5];
                n.r[8] = 0x1Cu64;
                n.w32((n.r[4] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802DA070u64;
                n.r[6] = n.r[23];
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

