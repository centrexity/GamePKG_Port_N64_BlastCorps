// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802AB0E8 {
            if v_pc < 0x802AA874 {
                if v_pc < 0x802AA3F8 {
                    if v_pc < 0x802AA1CC {
                        if v_pc >= 0x802AA000 && v_pc <= 0x802AA034 { f_802aa000(n); }
                        else                         if v_pc >= 0x802AA094 && v_pc <= 0x802AA114 { f_802aa094(n); }
                        else                         if v_pc >= 0x802AA13C && v_pc <= 0x802AA190 { f_802aa13c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AA1CC && v_pc <= 0x802AA254 { f_802aa1cc(n); }
                        else                         if v_pc >= 0x802AA260 && v_pc <= 0x802AA284 { f_802aa260(n); }
                        else                         if v_pc >= 0x802AA2E4 && v_pc <= 0x802AA2E4 { f_802aa2e4(n); }
                        else                         if v_pc >= 0x802AA364 && v_pc <= 0x802AA3E4 { f_802aa364(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802AA634 {
                        if v_pc >= 0x802AA3F8 && v_pc <= 0x802AA438 { f_802aa3f8(n); }
                        else                         if v_pc >= 0x802AA460 && v_pc <= 0x802AA4F8 { f_802aa460(n); }
                        else                         if v_pc >= 0x802AA500 && v_pc <= 0x802AA59C { f_802aa500(n); }
                        else                         if v_pc >= 0x802AA5A8 && v_pc <= 0x802AA630 { f_802aa5a8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AA634 && v_pc <= 0x802AA680 { f_802aa634(n); }
                        else                         if v_pc >= 0x802AA684 && v_pc <= 0x802AA6D0 { f_802aa684(n); }
                        else                         if v_pc >= 0x802AA730 && v_pc <= 0x802AA7C0 { f_802aa730(n); }
                        else                         if v_pc >= 0x802AA7D0 && v_pc <= 0x802AA85C { f_802aa7d0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802AAC80 {
                    if v_pc < 0x802AAA60 {
                        if v_pc >= 0x802AA874 && v_pc <= 0x802AA8FC { f_802aa874(n); }
                        else                         if v_pc >= 0x802AA904 && v_pc <= 0x802AA984 { f_802aa904(n); }
                        else                         if v_pc >= 0x802AA998 && v_pc <= 0x802AAA18 { f_802aa998(n); }
                        else                         if v_pc >= 0x802AAA28 && v_pc <= 0x802AAA54 { f_802aaa28(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AAA60 && v_pc <= 0x802AAA60 { f_802aaa60(n); }
                        else                         if v_pc >= 0x802AAAE0 && v_pc <= 0x802AAAE0 { f_802aaae0(n); }
                        else                         if v_pc >= 0x802AAB60 && v_pc <= 0x802AABA4 { f_802aab60(n); }
                        else                         if v_pc >= 0x802AABE4 && v_pc <= 0x802AAC58 { f_802aabe4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802AAEF4 {
                        if v_pc >= 0x802AAC80 && v_pc <= 0x802AACF0 { f_802aac80(n); }
                        else                         if v_pc >= 0x802AAD0C && v_pc <= 0x802AADA4 { f_802aad0c(n); }
                        else                         if v_pc >= 0x802AADAC && v_pc <= 0x802AAE38 { f_802aadac(n); }
                        else                         if v_pc >= 0x802AAE54 && v_pc <= 0x802AAEEC { f_802aae54(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AAEF4 && v_pc <= 0x802AAF9C { f_802aaef4(n); }
                        else                         if v_pc >= 0x802AAFA4 && v_pc <= 0x802AAFD4 { f_802aafa4(n); }
                        else                         if v_pc >= 0x802AAFDC && v_pc <= 0x802AAFDC { f_802aafdc(n); }
                        else                         if v_pc >= 0x802AB05C && v_pc <= 0x802AB0E0 { f_802ab05c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802AB80C {
                if v_pc < 0x802AB464 {
                    if v_pc < 0x802AB234 {
                        if v_pc >= 0x802AB0E8 && v_pc <= 0x802AB0E8 { f_802ab0e8(n); }
                        else                         if v_pc >= 0x802AB168 && v_pc <= 0x802AB1A0 { f_802ab168(n); }
                        else                         if v_pc >= 0x802AB1B0 && v_pc <= 0x802AB1B0 { f_802ab1b0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AB234 && v_pc <= 0x802AB234 { f_802ab234(n); }
                        else                         if v_pc >= 0x802AB2B8 && v_pc <= 0x802AB2B8 { f_802ab2b8(n); }
                        else                         if v_pc >= 0x802AB33C && v_pc <= 0x802AB3C0 { f_802ab33c(n); }
                        else                         if v_pc >= 0x802AB3DC && v_pc <= 0x802AB460 { f_802ab3dc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802AB628 {
                        if v_pc >= 0x802AB464 && v_pc <= 0x802AB4C4 { f_802ab464(n); }
                        else                         if v_pc >= 0x802AB50C && v_pc <= 0x802AB580 { f_802ab50c(n); }
                        else                         if v_pc >= 0x802AB588 && v_pc <= 0x802AB5D0 { f_802ab588(n); }
                        else                         if v_pc >= 0x802AB5D8 && v_pc <= 0x802AB620 { f_802ab5d8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AB628 && v_pc <= 0x802AB6A0 { f_802ab628(n); }
                        else                         if v_pc >= 0x802AB6C4 && v_pc <= 0x802AB764 { f_802ab6c4(n); }
                        else                         if v_pc >= 0x802AB76C && v_pc <= 0x802AB7B4 { f_802ab76c(n); }
                        else                         if v_pc >= 0x802AB7BC && v_pc <= 0x802AB804 { f_802ab7bc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802ABBD8 {
                    if v_pc < 0x802AB9E8 {
                        if v_pc >= 0x802AB80C && v_pc <= 0x802AB854 { f_802ab80c(n); }
                        else                         if v_pc >= 0x802AB85C && v_pc <= 0x802AB8D8 { f_802ab85c(n); }
                        else                         if v_pc >= 0x802AB8FC && v_pc <= 0x802AB960 { f_802ab8fc(n); }
                        else                         if v_pc >= 0x802AB96C && v_pc <= 0x802AB9DC { f_802ab96c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802AB9E8 && v_pc <= 0x802ABA60 { f_802ab9e8(n); }
                        else                         if v_pc >= 0x802ABA64 && v_pc <= 0x802ABAD8 { f_802aba64(n); }
                        else                         if v_pc >= 0x802ABADC && v_pc <= 0x802ABB1C { f_802abadc(n); }
                        else                         if v_pc >= 0x802ABB3C && v_pc <= 0x802ABBD0 { f_802abb3c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802ABE28 {
                        if v_pc >= 0x802ABBD8 && v_pc <= 0x802ABC48 { f_802abbd8(n); }
                        else                         if v_pc >= 0x802ABC6C && v_pc <= 0x802ABCC8 { f_802abc6c(n); }
                        else                         if v_pc >= 0x802ABCDC && v_pc <= 0x802ABD78 { f_802abcdc(n); }
                        else                         if v_pc >= 0x802ABD88 && v_pc <= 0x802ABE24 { f_802abd88(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802ABE28 && v_pc <= 0x802ABEAC { f_802abe28(n); }
                        else                         if v_pc >= 0x802ABEB4 && v_pc <= 0x802ABF28 { f_802abeb4(n); }
                        else                         if v_pc >= 0x802ABF30 && v_pc <= 0x802ABF94 { f_802abf30(n); }
                        else                         if v_pc >= 0x802ABFC8 && v_pc <= 0x802ABFF8 { f_802abfc8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802AA000 || nxt > 0x802ABFF8 { return; }
    }
}

pub fn f_802aa000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA000 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AA008u64;
                n.cycles = cyc; n.pc = 0x802AA2E4; return;
            }
            0x802AA008 => {
                cyc += 3;
                n.r[4] = ((n.r[10] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802AA018;
                } else {
                    cur_pc = 0x802AA014;
                }
            }
            0x802AA014 => {
                cyc += 2;
                n.r[4] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AA018;
            }
            0x802AA018 => {
                cyc += 3;
                n.r[1] = if n.r[3] < n.r[4] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9FA8; return;
                } else {
                    cur_pc = 0x802AA024;
                }
            }
            0x802AA024 => {
                cyc += 4;
                n.r[11] = n.r[2];
                n.r[3] = n.r[4];
                let b_taken = 0u64 == 0u64;
                n.r[14] = n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A9FA8; return;
                } else {
                    cur_pc = 0x802AA034;
                }
            }
            0x802AA034 => {
                cyc += 24;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa094(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA094 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[12]);
                n.r[20] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[25]);
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFE718)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[12] = n.r[8];
                n.r[21] = 0xFFFFFFFF803C0000u64;
                n.div(n.r[12] as i32, n.r[20] as i32);
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFE71C)) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[13] = n.r[9];
                cur_pc = 0x802AA114;
            }
            0x802AA114 => {
                cyc += 10;
                n.r[22] = 0xFFFFFFFF803C0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFE720)) as i32 as i64 as u64;
                n.r[22] = n.r16(n.r[22] as u32) as u64;
                n.r[14] = 0xFFFFFFFF803C0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDB10)) as i32 as i64 as u64;
                n.r[3] = 0x5F50000u64;
                n.r[5] = 0x0u64;
                n.r[3] = n.r[3] | 0xE0FFu64;
                let b_taken = n.r[20] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA140; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AA13C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa13c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA13C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802AA13C); return;
            }
            0x802AA140 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[20] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802AA158;
                } else {
                    cur_pc = 0x802AA14C;
                }
            }
            0x802AA14C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x802AA158;
                } else {
                    cur_pc = 0x802AA154;
                }
            }
            0x802AA154 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802AA154); return;
            }
            0x802AA158 => {
                cyc += 7;
                n.r[12] = n.lo;
                n.r[20] = n.lo;
                n.div(n.r[13] as i32, n.r[21] as i32);
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802AA178;
                } else {
                    cur_pc = 0x802AA174;
                }
            }
            0x802AA174 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802AA174); return;
            }
            0x802AA178 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[21] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802AA190;
                } else {
                    cur_pc = 0x802AA184;
                }
            }
            0x802AA184 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x802AA190;
                } else {
                    cur_pc = 0x802AA18C;
                }
            }
            0x802AA18C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802AA18C); return;
            }
            0x802AA190 => {
                cyc += 16;
                n.r[13] = n.lo;
                n.r[21] = n.lo;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.mult(n.r[22] as i32, n.r[21] as i32);
                n.r[21] = n.lo;
                n.r[21] = ((n.r[21] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4400), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x43FC), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802AA1CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa1cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA1CC => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA284; return;
                } else {
                    cur_pc = 0x802AA1D4;
                }
            }
            0x802AA1D4 => {
                cyc += 20;
                n.r[17] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[18] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[19] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[20] = n.r16((n.r[15] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[21] = n.r16((n.r[15] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[22] = n.r16((n.r[15] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[23] = n.r16((n.r[15] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32) << 5) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32) << 5) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32) << 5) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32) << 5) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AA224u64;
                n.r[25] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA5E0; return;
            }
            0x802AA224 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AA1CC; return; }
                    cur_pc = 0x802AA1CC;
                } else {
                    cur_pc = 0x802AA22C;
                }
            }
            0x802AA22C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AA234u64;
                n.cycles = cyc; n.pc = 0x802AA460; return;
            }
            0x802AA234 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AA1CC; return; }
                    cur_pc = 0x802AA1CC;
                } else {
                    cur_pc = 0x802AA23C;
                }
            }
            0x802AA23C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AA244u64;
                n.cycles = cyc; n.pc = 0x802AA2E4; return;
            }
            0x802AA244 => {
                cyc += 3;
                n.r[4] = ((n.r[10] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802AA254;
                } else {
                    cur_pc = 0x802AA250;
                }
            }
            0x802AA250 => {
                cyc += 2;
                n.r[4] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AA254;
            }
            0x802AA254 => {
                cyc += 3;
                n.r[1] = if n.r[3] < n.r[4] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AA1CC; return; }
                    cur_pc = 0x802AA1CC;
                } else {
                    n.cycles = cyc; n.pc = 0x802AA260; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa260(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA260 => {
                cyc += 9;
                n.r[5] = ((n.r[15] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x43F8), n.r[5] as u32);
                n.r[5] = 0x1u64;
                n.r[11] = n.r[2];
                n.r[3] = n.r[4];
                n.r[30] = n.r8((n.r[15] as u32).wrapping_sub(0x1)) as u64;
                let b_taken = n.r[30] == 0u64;
                n.r[30] = n.r8((n.r[15] as u32).wrapping_sub(0x2)) as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA1CC; return;
                } else {
                    cur_pc = 0x802AA284;
                }
            }
            0x802AA284 => {
                cyc += 24;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa2e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA2E4 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[15]);
                n.r[11] = ((n.r[18] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[19] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[11] as i64, n.r[15] as i64);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.r[12] = ((n.r[19] as u32).wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[18] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.r[13] = ((n.r[17] as u32).wrapping_sub(n.r[23] as u32)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.r[10] = ((n.r[17] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.r[2] = 0xFFFFFFFFFF670000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.r[2] | 0x6981u64;
                n.r[3] = n.lo;
                n.dmult(n.r[12] as i64, n.r[14] as i64);
                n.r[4] = n.lo;
                n.r[3] = n.r[3].wrapping_sub(n.r[4]);
                n.dmult(n.r[12] as i64, n.r[13] as i64);
                n.r[4] = n.lo;
                n.dmult(n.r[10] as i64, n.r[15] as i64);
                n.r[5] = n.lo;
                n.r[4] = n.r[4].wrapping_sub(n.r[5]);
                n.cycles = cyc; n.pc = 0x802AA364; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa364(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA364 => {
                cyc += 33;
                n.dmult(n.r[10] as i64, n.r[14] as i64);
                n.r[5] = n.lo;
                n.dmult(n.r[11] as i64, n.r[13] as i64);
                n.r[11] = 0xFFFFFFFFFFFFFC18u64;
                n.r[6] = n.lo;
                n.r[5] = n.r[5].wrapping_sub(n.r[6]);
                n.dmult(n.r[3] as i64, n.r[20] as i64);
                n.r[6] = n.lo;
                n.dmult(n.r[4] as i64, n.r[21] as i64);
                n.r[7] = n.lo;
                n.r[6] = n.r[6].wrapping_add(n.r[7]);
                n.dmult(n.r[5] as i64, n.r[22] as i64);
                n.r[7] = n.lo;
                n.r[6] = n.r[6].wrapping_add(n.r[7]);
                n.r[6] = 0u64.wrapping_sub(n.r[6]);
                n.dmult(n.r[3] as i64, n.r[8] as i64);
                n.r[10] = n.lo;
                n.dmult(n.r[4] as i64, n.r[11] as i64);
                n.r[11] = n.lo;
                n.r[10] = n.r[10].wrapping_add(n.r[11]);
                n.dmult(n.r[5] as i64, n.r[9] as i64);
                n.r[11] = n.lo;
                cur_pc = 0x802AA3E4;
            }
            0x802AA3E4 => {
                cyc += 5;
                n.r[10] = n.r[10].wrapping_add(n.r[11]);
                n.r[10] = n.r[10].wrapping_add(n.r[6]);
                n.fpu_dmtc1(0, n.r[10]);
                let b_taken = n.r[4] == 0u64;
                n.fpu_l(33, 0, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA438; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AA3F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa3f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA3F8 => {
                cyc += 17;
                n.r[10] = 0x7D0u64;
                n.dmult(n.r[4] as i64, n.r[10] as i64);
                n.r[10] = n.lo;
                n.fpu_dmtc1(2, n.r[10]);
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x5C50)) as i32 as i64 as u64;
                n.fpu_l(33, 2, 2);
                n.fpu_d(3, 0, 0, 2);
                n.fpu_ldc1(2, n.r[10] as u32);
                n.r[10] = 0xFFFFFFFFFFFFFC18u64;
                n.fpu_d(5, 0, 0, 0);
                n.fpu_d(2, 4, 2, 0);
                n.fpu_d(37, 4, 4, 0);
                n.r[2] = n.fpu_dmfc1(4);
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AA438;
            }
            0x802AA438 => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa460(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA460 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.r[10] = ((n.r[20] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[22] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(14, n.r[10] as u32);
                n.fpu_mtc1(16, n.r[11] as u32);
                n.r[1] = 0x40000000u64;
                n.fpu_w(32, 14, 14);
                n.fpu_mtc1(22, n.r[1] as u32);
                n.fpu_mtc1(10, n.r[8] as u32);
                n.fpu_mtc1(12, n.r[9] as u32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.fpu_w(32, 16, 16);
                n.fpu_mtc1(0, 0u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[13]);
                n.fpu_s(3, 18, 14, 22);
                n.fpu_mtc1(14, n.r[17] as u32);
                n.r[3] = 0x4u64;
                n.r[2] = 0x1u64;
                n.fpu_w(32, 14, 14);
                n.fpu_w(32, 10, 10);
                n.fpu_s(3, 20, 16, 22);
                n.fpu_mtc1(16, n.r[19] as u32);
                n.fpu_w(32, 16, 16);
                n.fpu_s(0, 18, 14, 18);
                n.fpu_s(3, 18, 18, 22);
                n.fpu_s(0, 20, 16, 20);
                n.fpu_w(32, 12, 12);
                cur_pc = 0x802AA4E0;
            }
            0x802AA4E0 => {
                cyc += 2;
                n.fpu_s(3, 20, 20, 22);
                cur_pc = 0x802AA4E4;
            }
            0x802AA4E4 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA5C0; return;
                } else {
                    cur_pc = 0x802AA4F0;
                }
            }
            0x802AA4F0 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA538; return;
                } else {
                    cur_pc = 0x802AA4F8;
                }
            }
            0x802AA4F8 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA51C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AA500; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa500(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA500 => {
                cyc += 7;
                n.fpu_mtc1(2, n.r[20] as u32);
                n.fpu_mtc1(4, n.r[22] as u32);
                n.r[12] = ((n.r[25] as u32).wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[23] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 2, 2);
                let b_taken = 0u64 == 0u64;
                n.fpu_w(32, 4, 4);
                if b_taken {
                    cur_pc = 0x802AA550;
                } else {
                    cur_pc = 0x802AA51C;
                }
            }
            0x802AA51C => {
                cyc += 7;
                n.fpu_mtc1(2, n.r[17] as u32);
                n.fpu_mtc1(4, n.r[19] as u32);
                n.r[12] = ((n.r[25] as u32).wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[23] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 2, 2);
                let b_taken = 0u64 == 0u64;
                n.fpu_w(32, 4, 4);
                if b_taken {
                    cur_pc = 0x802AA550;
                } else {
                    cur_pc = 0x802AA538;
                }
            }
            0x802AA538 => {
                cyc += 7;
                n.fpu_mtc1(2, n.r[17] as u32);
                n.fpu_mtc1(4, n.r[19] as u32);
                n.r[12] = ((n.r[22] as u32).wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[20] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                cur_pc = 0x802AA550;
            }
            0x802AA550 => {
                cyc += 12;
                n.fpu_mtc1(26, n.r[12] as u32);
                n.fpu_mtc1(28, n.r[13] as u32);
                n.fpu_s(1, 14, 10, 2);
                n.fpu_w(32, 26, 26);
                n.fpu_w(32, 28, 28);
                n.fpu_s(2, 14, 14, 26);
                n.fpu_s(1, 16, 12, 4);
                n.fpu_s(2, 16, 16, 28);
                n.fpu_s(1, 14, 14, 16);
                n.fpu_s(50, 0, 14, 0);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA4E4; return;
                } else {
                    cur_pc = 0x802AA580;
                }
            }
            0x802AA580 => {
                cyc += 7;
                n.fpu_s(1, 22, 18, 2);
                n.fpu_s(1, 24, 20, 4);
                n.fpu_s(2, 22, 22, 26);
                n.fpu_s(63, 0, 14, 0);
                n.fpu_s(2, 24, 24, 28);
                let b_taken = !n.fpu_cond();
                n.fpu_s(1, 22, 22, 24);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA5B0; return;
                } else {
                    cur_pc = 0x802AA59C;
                }
            }
            0x802AA59C => {
                cyc += 3;
                n.fpu_s(60, 0, 22, 0);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA4E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AA5A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa5a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA5A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802AA5BC;
                } else {
                    cur_pc = 0x802AA5B0;
                }
            }
            0x802AA5B0 => {
                cyc += 3;
                n.fpu_s(63, 0, 22, 0);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA4E4; return;
                } else {
                    cur_pc = 0x802AA5BC;
                }
            }
            0x802AA5BC => {
                cyc += 2;
                n.r[2] = 0x0u64;
                cur_pc = 0x802AA5C0;
            }
            0x802AA5C0 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AA5E0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[10]);
                n.r[10] = n.r[17];
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[13]);
                n.r[1] = if (n.r[20] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = n.r[19];
                n.r[12] = n.r[17];
                let b_taken = n.r[1] == 0u64;
                n.r[13] = n.r[19];
                if b_taken {
                    cur_pc = 0x802AA614;
                } else {
                    cur_pc = 0x802AA610;
                }
            }
            0x802AA610 => {
                cyc += 2;
                n.r[10] = n.r[20];
                cur_pc = 0x802AA614;
            }
            0x802AA614 => {
                cyc += 3;
                n.r[1] = if (n.r[23] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802AA624;
                } else {
                    cur_pc = 0x802AA620;
                }
            }
            0x802AA620 => {
                cyc += 2;
                n.r[10] = n.r[23];
                cur_pc = 0x802AA624;
            }
            0x802AA624 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (n.r[20] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA634; return;
                } else {
                    cur_pc = 0x802AA630;
                }
            }
            0x802AA630 => {
                cyc += 2;
                n.r[12] = n.r[20];
                n.cycles = cyc; n.pc = 0x802AA634; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa634(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA634 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (n.r[23] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802AA644;
                } else {
                    cur_pc = 0x802AA640;
                }
            }
            0x802AA640 => {
                cyc += 2;
                n.r[12] = n.r[23];
                cur_pc = 0x802AA644;
            }
            0x802AA644 => {
                cyc += 3;
                n.r[1] = if (n.r[22] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802AA654;
                } else {
                    cur_pc = 0x802AA650;
                }
            }
            0x802AA650 => {
                cyc += 2;
                n.r[11] = n.r[22];
                cur_pc = 0x802AA654;
            }
            0x802AA654 => {
                cyc += 3;
                n.r[1] = if (n.r[25] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802AA664;
                } else {
                    cur_pc = 0x802AA660;
                }
            }
            0x802AA660 => {
                cyc += 2;
                n.r[11] = n.r[25];
                cur_pc = 0x802AA664;
            }
            0x802AA664 => {
                cyc += 3;
                n.r[1] = if (n.r[13] as i64) < (n.r[22] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802AA674;
                } else {
                    cur_pc = 0x802AA670;
                }
            }
            0x802AA670 => {
                cyc += 2;
                n.r[13] = n.r[22];
                cur_pc = 0x802AA674;
            }
            0x802AA674 => {
                cyc += 3;
                n.r[1] = if (n.r[13] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA684; return;
                } else {
                    cur_pc = 0x802AA680;
                }
            }
            0x802AA680 => {
                cyc += 2;
                n.r[13] = n.r[25];
                n.cycles = cyc; n.pc = 0x802AA684; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa684(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA684 => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802AA6B0;
                } else {
                    cur_pc = 0x802AA690;
                }
            }
            0x802AA690 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802AA6B0;
                } else {
                    cur_pc = 0x802AA698;
                }
            }
            0x802AA698 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802AA6B0;
                } else {
                    cur_pc = 0x802AA6A0;
                }
            }
            0x802AA6A0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802AA6B0;
                } else {
                    cur_pc = 0x802AA6A8;
                }
            }
            0x802AA6A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802AA6B4;
                } else {
                    cur_pc = 0x802AA6B0;
                }
            }
            0x802AA6B0 => {
                cyc += 2;
                n.r[2] = 0x0u64;
                cur_pc = 0x802AA6B4;
            }
            0x802AA6B4 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AA6D0 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[1] as u32).wrapping_sub(0x2C6E), n.r[8] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[20] = n.r[4];
                n.r[21] = n.r[5];
                n.r[22] = n.r[6];
                n.w16((n.r[1] as u32).wrapping_sub(0x2C70), n.r[7] as u16);
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AA730u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C6C), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa730(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA730 => {
                cyc += 13;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AA764 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = n.r[24];
                n.r[8] = n.r[23];
                n.r[9] = n.r[23];
                n.r[31] = 0xFFFFFFFF802AA780u64;
                n.r[10] = n.r[23];
                n.cycles = cyc; n.pc = 0x802ACC68; return;
            }
            0x802AA780 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AA798u64;
                n.r[8] = n.r16(n.r[8] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802ACBDC; return;
            }
            0x802AA798 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[18] = n.r[24];
                n.r[31] = 0xFFFFFFFF802AA7A8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x802AA7A8 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AA7C0u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as u64;
                n.cycles = cyc; n.pc = 0x802ACB50; return;
            }
            0x802AA7C0 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[18] = n.r[24];
                n.r[31] = 0xFFFFFFFF802AA7D0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa7d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA7D0 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AA7E8u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as u64;
                n.cycles = cyc; n.pc = 0x802ACAC4; return;
            }
            0x802AA7E8 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[18] = n.r[24];
                n.r[31] = 0xFFFFFFFF802AA7F8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x802AA7F8 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.r[8] = ((n.r[20] as u32) << 11) as i32 as i64 as u64;
                n.r[9] = ((n.r[21] as u32) << 11) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AA810u64;
                n.r[10] = ((n.r[22] as u32) << 11) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACA60; return;
            }
            0x802AA810 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[18] = n.r[24];
                n.r[31] = 0xFFFFFFFF802AA820u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x802AA820 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AA828u64;
                n.cycles = cyc; n.pc = 0x802AC8CC; return;
            }
            0x802AA828 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AA838 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.r[11] = 0x8u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AA85C;
            }
            0x802AA85C => {
                cyc += 6;
                n.r[12] = n.r64(n.r[8] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                n.w64((n.r[9] as u32).wrapping_sub(0x8), n.r[12]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AA85C; return; }
                    cur_pc = 0x802AA85C;
                } else {
                    n.cycles = cyc; n.pc = 0x802AA874; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa874(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA874 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AA890 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[16]);
                let b_taken = n.r[5] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[21]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AABA4; return;
                } else {
                    cur_pc = 0x802AA8C4;
                }
            }
            0x802AA8C4 => {
                cyc += 7;
                n.r[7] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.r[14] = n.r[11];
                n.r[12] = 0x10u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AA8DC;
            }
            0x802AA8DC => {
                cyc += 6;
                n.r[13] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.w32((n.r[11] as u32).wrapping_sub(0x4), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AA8DC; return; }
                    cur_pc = 0x802AA8DC;
                } else {
                    cur_pc = 0x802AA8F4;
                }
            }
            0x802AA8F4 => {
                cyc += 3;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x802AA8FC;
            }
            0x802AA8FC => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AAA60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AA904; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa904(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA904 => {
                cyc += 6;
                n.r[7] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFBB98)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.r[10] = 0x0u64;
                cur_pc = 0x802AA918;
            }
            0x802AA918 => {
                cyc += 4;
                n.r[12] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = 0x0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AA924;
            }
            0x802AA924 => {
                cyc += 25;
                n.r[13] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[12] as u32) as u64;
                n.r[21] = n.r16((n.r[12] as u32).wrapping_add(0x20)) as u64;
                n.r[16] = n.r16(n.r[13] as u32) as u64;
                n.r[15] = n.r[15] << 48;
                n.r[15] = ((n.r[15] as i64) >> 32) as u64;
                n.r[15] = n.r[15] | n.r[21];
                n.r[21] = n.r16((n.r[13] as u32).wrapping_add(0x20)) as u64;
                n.r[16] = n.r[16] << 48;
                n.r[16] = ((n.r[16] as i64) >> 32) as u64;
                n.r[16] = n.r[16] | n.r[21];
                n.dmult(n.r[15] as i64, n.r[16] as i64);
                n.r[15] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[21] = n.r16((n.r[12] as u32).wrapping_add(0x22)) as u64;
                n.r[16] = n.r16((n.r[13] as u32).wrapping_add(0x8)) as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                n.r[16] = n.r[16] << 48;
                n.r[16] = ((n.r[16] as i64) >> 32) as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[17] = n.lo;
                n.r[15] = n.r[15] << 48;
                n.r[15] = ((n.r[15] as i64) >> 32) as u64;
                cur_pc = 0x802AA984;
            }
            0x802AA984 => {
                cyc += 6;
                n.r[15] = n.r[15] | n.r[21];
                n.r[21] = n.r16((n.r[13] as u32).wrapping_add(0x28)) as u64;
                n.r[16] = n.r[16] | n.r[21];
                n.dmult(n.r[15] as i64, n.r[16] as i64);
                n.r[21] = n.r16((n.r[12] as u32).wrapping_add(0x24)) as u64;
                n.cycles = cyc; n.pc = 0x802AA998; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aa998(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AA998 => {
                cyc += 4;
                n.r[16] = n.r16((n.r[13] as u32).wrapping_add(0x10)) as u64;
                n.r[16] = n.r[16] << 48;
                n.r[16] = ((n.r[16] as i64) >> 32) as u64;
                cur_pc = 0x802AA9A4;
            }
            0x802AA9A4 => {
                cyc += 25;
                n.r[15] = n.lo;
                n.r[17] = n.r[17].wrapping_add(n.r[15]);
                n.r[15] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as u64;
                n.r[15] = n.r[15] << 48;
                n.r[15] = ((n.r[15] as i64) >> 32) as u64;
                n.r[15] = n.r[15] | n.r[21];
                n.r[21] = n.r16((n.r[13] as u32).wrapping_add(0x30)) as u64;
                n.r[16] = n.r[16] | n.r[21];
                n.dmult(n.r[15] as i64, n.r[16] as i64);
                n.r[21] = n.r16((n.r[12] as u32).wrapping_add(0x26)) as u64;
                n.r[16] = n.r16((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[16] = n.r[16] << 48;
                n.r[16] = ((n.r[16] as i64) >> 32) as u64;
                n.r[15] = n.lo;
                n.r[17] = n.r[17].wrapping_add(n.r[15]);
                n.r[15] = n.r16((n.r[12] as u32).wrapping_add(0x6)) as u64;
                n.r[15] = n.r[15] << 48;
                n.r[15] = ((n.r[15] as i64) >> 32) as u64;
                n.r[15] = n.r[15] | n.r[21];
                n.r[21] = n.r16((n.r[13] as u32).wrapping_add(0x38)) as u64;
                n.r[16] = n.r[16] | n.r[21];
                n.dmult(n.r[15] as i64, n.r[16] as i64);
                n.r[15] = n.lo;
                n.r[17] = n.r[17].wrapping_add(n.r[15]);
                cur_pc = 0x802AAA04;
            }
            0x802AAA04 => {
                cyc += 5;
                n.r[17] = ((n.r[17] as i64) >> 16) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x1E), n.r[17] as u16);
                n.r[17] = ((n.r[17] as i32) >> 16) as i64 as u64;
                let b_taken = n.r[11] != n.r[1];
                n.w16((n.r[18] as u32).wrapping_sub(0x2), n.r[17] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA924; return;
                } else {
                    cur_pc = 0x802AAA18;
                }
            }
            0x802AAA18 => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA918; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AAA28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aaa28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AAA28 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBB98)) as i32 as i64 as u64;
                n.r[12] = 0x10u64;
                cur_pc = 0x802AAA3C;
            }
            0x802AAA3C => {
                cyc += 6;
                n.r[13] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.w32((n.r[10] as u32).wrapping_sub(0x4), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AAA3C; return; }
                    cur_pc = 0x802AAA3C;
                } else {
                    cur_pc = 0x802AAA54;
                }
            }
            0x802AAA54 => {
                cyc += 3;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AA8FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AAA60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aaa60(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AAA60 => {
                cyc += 33;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBB58)) as i32 as i64 as u64;
                n.r[12] = n.r16(n.r[11] as u32) as u64;
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x20)) as u64;
                n.r[13] = n.r16((n.r[11] as u32).wrapping_add(0x8)) as u64;
                n.r[12] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = n.r[12] | n.r[21];
                n.mult(n.r[12] as i32, n.r[2] as i32);
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x28)) as u64;
                n.r[13] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0x10)) as u64;
                n.r[13] = n.r[13] | n.r[21];
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x30)) as u64;
                n.r[14] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[11] as u32).wrapping_add(0x18)) as u64;
                n.r[14] = n.r[14] | n.r[21];
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x38)) as u64;
                n.r[12] = n.lo;
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x22)) as u64;
                n.r[15] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.mult(n.r[13] as i32, n.r[3] as i32);
                n.r[13] = n.lo;
                n.r[16] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as u64;
                n.mult(n.r[14] as i32, n.r[4] as i32);
                n.r[13] = n.r16((n.r[11] as u32).wrapping_add(0xA)) as u64;
                n.r[12] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = n.r[12] | n.r[21];
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x2A)) as u64;
                n.r[13] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = n.r[13] | n.r[21];
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x32)) as u64;
                n.cycles = cyc; n.pc = 0x802AAAE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aaae0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AAAE0 => {
                cyc += 33;
                n.r[14] = n.lo;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0x12)) as u64;
                n.mult(n.r[12] as i32, n.r[2] as i32);
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = n.r[14] | n.r[21];
                n.r[15] = n.r16((n.r[11] as u32).wrapping_add(0x1A)) as u64;
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x3A)) as u64;
                n.r[15] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r[15] | n.r[21];
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x24)) as u64;
                n.r[12] = n.lo;
                n.mult(n.r[13] as i32, n.r[3] as i32);
                n.r[13] = n.lo;
                n.r[17] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0x4)) as u64;
                n.mult(n.r[14] as i32, n.r[4] as i32);
                n.r[13] = n.r16((n.r[11] as u32).wrapping_add(0xC)) as u64;
                n.r[12] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = n.r[12] | n.r[21];
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x2C)) as u64;
                n.r[13] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = n.r[13] | n.r[21];
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x34)) as u64;
                n.r[14] = n.lo;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0x14)) as u64;
                n.mult(n.r[12] as i32, n.r[2] as i32);
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAB60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aab60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AAB60 => {
                cyc += 18;
                n.r[14] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = n.r[14] | n.r[21];
                n.r[15] = n.r16((n.r[11] as u32).wrapping_add(0x1C)) as u64;
                n.r[21] = n.r16((n.r[11] as u32).wrapping_add(0x3C)) as u64;
                n.r[15] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r[15] | n.r[21];
                n.r[12] = n.lo;
                n.mult(n.r[13] as i32, n.r[3] as i32);
                n.r[13] = n.lo;
                n.r[18] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.mult(n.r[14] as i32, n.r[4] as i32);
                n.r[14] = n.lo;
                n.r[18] = ((n.r[18] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AABA4;
            }
            0x802AABA4 => {
                cyc += 16;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = ((n.r[16] as i32) >> 11) as i64 as u64;
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[3] = ((n.r[17] as i32) >> 11) as i64 as u64;
                n.r[4] = ((n.r[18] as i32) >> 11) as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aabe4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AABE4 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFBBEC)) as i32 as i64 as u64;
                n.r[19] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFBDB0)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[12] as u32) as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802AAC18;
            }
            0x802AAC18 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AACC0; return;
                } else {
                    cur_pc = 0x802AAC20;
                }
            }
            0x802AAC20 => {
                cyc += 2;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x802AAC24;
            }
            0x802AAC24 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[14];
                if b_taken {
                    n.r[14] = ((n.r[14] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                    cur_pc = 0x802AAC38;
                } else {
                    cur_pc = 0x802AAC2C;
                }
            }
            0x802AAC2C => {
                cyc += 3;
                n.r[2] = n.r16((n.r[16] as u32).wrapping_add(0x36)) as u64;
                let b_taken = n.r[2] != n.r[11];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AAC24; return; }
                    cur_pc = 0x802AAC24;
                } else {
                    cur_pc = 0x802AAC38;
                }
            }
            0x802AAC38 => {
                cyc += 8;
                n.w16((n.r[16] as u32).wrapping_add(0x36), n.r[11] as u16);
                n.r[2] = n.r16(n.r[19] as u32) as i16 as i64 as u64;
                n.r[3] = n.r16((n.r[19] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x24), n.r[2] as u16);
                n.w16((n.r[16] as u32).wrapping_add(0x26), n.r[3] as u16);
                n.r[31] = 0xFFFFFFFF802AAC58u64;
                n.w16((n.r[16] as u32).wrapping_add(0x28), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802AA890; return;
            }
            0x802AAC58 => {
                cyc += 10;
                n.w32(n.r[16] as u32, n.r[2] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x4), n.r[3] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x8), n.r[4] as u32);
                n.r[2] = n.r16((n.r[19] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[3] = n.r16((n.r[19] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x2A), n.r[2] as u16);
                n.w16((n.r[16] as u32).wrapping_add(0x2C), n.r[3] as u16);
                n.r[31] = 0xFFFFFFFF802AAC80u64;
                n.w16((n.r[16] as u32).wrapping_add(0x2E), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802AA890; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aac80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AAC80 => {
                cyc += 10;
                n.w32((n.r[16] as u32).wrapping_add(0xC), n.r[2] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x10), n.r[3] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x14), n.r[4] as u32);
                n.r[2] = n.r16((n.r[19] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[3] = n.r16((n.r[19] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x30), n.r[2] as u16);
                n.w16((n.r[16] as u32).wrapping_add(0x32), n.r[3] as u16);
                n.r[31] = 0xFFFFFFFF802AACA8u64;
                n.w16((n.r[16] as u32).wrapping_add(0x34), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802AA890; return;
            }
            0x802AACA8 => {
                cyc += 6;
                n.w32((n.r[16] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x1C), n.r[3] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AAC18; return;
                } else {
                    cur_pc = 0x802AACC0;
                }
            }
            0x802AACC0 => {
                cyc += 5;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AACD4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[10] = n.r[7];
                n.r[8] = n.r[5];
                n.r[9] = n.r[6];
                n.r[31] = 0xFFFFFFFF802AACF0u64;
                n.r[7] = n.r[4];
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802AACF0 => {
                cyc += 7;
                n.w16(n.r[10] as u32, n.r[11] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[12] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aad0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AAD0C => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF68)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[10]);
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBDB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[25]);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                cur_pc = 0x802AAD68;
            }
            0x802AAD68 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x6E)) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[11] != n.r[7];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AAD68; return; }
                    cur_pc = 0x802AAD68;
                } else {
                    cur_pc = 0x802AAD78;
                }
            }
            0x802AAD78 => {
                cyc += 7;
                n.r[17] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[10] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AAD94u64;
                n.r[25] = n.r32((n.r[10] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA5E0; return;
            }
            0x802AAD94 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AAD68; return; }
                    cur_pc = 0x802AAD68;
                } else {
                    cur_pc = 0x802AAD9C;
                }
            }
            0x802AAD9C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AADA4u64;
                n.cycles = cyc; n.pc = 0x802AA460; return;
            }
            0x802AADA4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AAD68; return; }
                    cur_pc = 0x802AAD68;
                } else {
                    n.cycles = cyc; n.pc = 0x802AADAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aadac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AADAC => {
                cyc += 7;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x24)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[10] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[10] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[10] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[10] as u32).wrapping_add(0x30)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AADC8u64;
                n.r[16] = n.r16((n.r[10] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAF64; return;
            }
            0x802AADC8 => {
                cyc += 21;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AAE1C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[10] = n.r[7];
                n.r[8] = n.r[5];
                n.r[9] = n.r[6];
                n.r[31] = 0xFFFFFFFF802AAE38u64;
                n.r[7] = n.r[4];
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802AAE38 => {
                cyc += 7;
                n.w32(n.r[10] as u32, n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aae54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AAE54 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF68)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[10]);
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBDB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[25]);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                cur_pc = 0x802AAEB0;
            }
            0x802AAEB0 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x6E)) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[11] != n.r[7];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AAEB0; return; }
                    cur_pc = 0x802AAEB0;
                } else {
                    cur_pc = 0x802AAEC0;
                }
            }
            0x802AAEC0 => {
                cyc += 7;
                n.r[17] = n.r16((n.r[10] as u32).wrapping_add(0x24)) as i16 as i64 as u64;
                n.r[19] = n.r16((n.r[10] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[20] = n.r16((n.r[10] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[22] = n.r16((n.r[10] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[23] = n.r16((n.r[10] as u32).wrapping_add(0x30)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AAEDCu64;
                n.r[25] = n.r16((n.r[10] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA5E0; return;
            }
            0x802AAEDC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AAEB0; return; }
                    cur_pc = 0x802AAEB0;
                } else {
                    cur_pc = 0x802AAEE4;
                }
            }
            0x802AAEE4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AAEECu64;
                n.cycles = cyc; n.pc = 0x802AA460; return;
            }
            0x802AAEEC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AAEB0; return; }
                    cur_pc = 0x802AAEB0;
                } else {
                    n.cycles = cyc; n.pc = 0x802AAEF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aaef4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AAEF4 => {
                cyc += 7;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[10] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AAF10u64;
                n.r[16] = n.r32((n.r[10] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAF64; return;
            }
            0x802AAF10 => {
                cyc += 21;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AAF64 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[17];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    cur_pc = 0x802AAF78;
                } else {
                    cur_pc = 0x802AAF70;
                }
            }
            0x802AAF70 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[19];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB1A0; return;
                } else {
                    cur_pc = 0x802AAF78;
                }
            }
            0x802AAF78 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[20];
                if b_taken {
                    cur_pc = 0x802AAF94;
                } else {
                    cur_pc = 0x802AAF80;
                }
            }
            0x802AAF80 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[22];
                if b_taken {
                    cur_pc = 0x802AAF94;
                } else {
                    cur_pc = 0x802AAF88;
                }
            }
            0x802AAF88 => {
                cyc += 3;
                n.r[11] = n.r[13];
                let b_taken = 0u64 == 0u64;
                n.r[12] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB1A0; return;
                } else {
                    cur_pc = 0x802AAF94;
                }
            }
            0x802AAF94 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[23];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AAFB0; return;
                } else {
                    cur_pc = 0x802AAF9C;
                }
            }
            0x802AAF9C => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AAFB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AAFA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aafa4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AAFA4 => {
                cyc += 3;
                n.r[11] = n.r[15];
                let b_taken = 0u64 == 0u64;
                n.r[12] = n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB1A0; return;
                } else {
                    cur_pc = 0x802AAFB0;
                }
            }
            0x802AAFB0 => {
                cyc += 5;
                n.r[2] = ((n.r[17] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[20] as u32).wrapping_sub(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[19] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[5] = ((n.r[22] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB0B0; return;
                } else {
                    cur_pc = 0x802AAFC4;
                }
            }
            0x802AAFC4 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB0C0; return;
                } else {
                    cur_pc = 0x802AAFCC;
                }
            }
            0x802AAFCC => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB0D0; return;
                } else {
                    cur_pc = 0x802AAFD4;
                }
            }
            0x802AAFD4 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB0E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AAFDC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aafdc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AAFDC => {
                cyc += 33;
                n.dmult(n.r[3] as i64, n.r[4] as i64);
                n.fpu_mtc1(14, n.r[2] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_w(32, 14, 14);
                n.fpu_mtc1(18, n.r[8] as u32);
                n.fpu_w(32, 18, 18);
                n.r[6] = n.lo;
                n.fpu_dmtc1(0, n.r[6]);
                n.dmult(n.r[5] as i64, n.r[2] as i64);
                n.fpu_l(32, 0, 0);
                n.r[7] = n.lo;
                n.fpu_dmtc1(2, n.r[7]);
                n.dmult(n.r[3] as i64, n.r[9] as i64);
                n.fpu_l(32, 2, 2);
                n.fpu_s(3, 4, 0, 2);
                n.r[18] = n.lo;
                n.fpu_dmtc1(8, n.r[18]);
                n.dmult(n.r[3] as i64, n.r[25] as i64);
                n.fpu_l(32, 8, 8);
                n.fpu_s(1, 4, 6, 4);
                n.r[18] = n.lo;
                n.fpu_dmtc1(12, n.r[18]);
                n.fpu_s(3, 10, 8, 2);
                n.fpu_l(32, 12, 12);
                n.fpu_s(3, 12, 12, 2);
                n.fpu_s(1, 10, 10, 12);
                n.fpu_mtc1(12, n.r[23] as u32);
                n.cycles = cyc; n.pc = 0x802AB05C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab05c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB05C => {
                cyc += 21;
                n.fpu_w(32, 12, 12);
                n.fpu_s(3, 12, 12, 14);
                n.fpu_s(0, 10, 10, 12);
                n.fpu_mtc1(12, n.r[8] as u32);
                n.fpu_w(32, 12, 12);
                n.fpu_s(3, 12, 12, 14);
                n.fpu_s(1, 10, 10, 12);
                n.fpu_s(3, 10, 10, 4);
                n.fpu_s(2, 16, 14, 10);
                n.fpu_s(0, 20, 16, 18);
                n.fpu_mtc1(18, n.r[23] as u32);
                n.fpu_w(32, 18, 18);
                n.fpu_s(1, 20, 20, 18);
                n.fpu_mtc1(18, n.r[3] as u32);
                n.fpu_w(32, 18, 18);
                let b_taken = 0u64 == 0u64;
                n.fpu_s(3, 20, 20, 18);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB0E8; return;
                } else {
                    cur_pc = 0x802AB0B0;
                }
            }
            0x802AB0B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB0B8u64;
                n.cycles = cyc; n.pc = 0x802AB1B0; return;
            }
            0x802AB0B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB0E8; return;
                } else {
                    cur_pc = 0x802AB0C0;
                }
            }
            0x802AB0C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB0C8u64;
                n.cycles = cyc; n.pc = 0x802AB234; return;
            }
            0x802AB0C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB0E8; return;
                } else {
                    cur_pc = 0x802AB0D0;
                }
            }
            0x802AB0D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB0D8u64;
                n.cycles = cyc; n.pc = 0x802AB2B8; return;
            }
            0x802AB0D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB0E8; return;
                } else {
                    cur_pc = 0x802AB0E0;
                }
            }
            0x802AB0E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB0E8u64;
                n.cycles = cyc; n.pc = 0x802AB33C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab0e8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB0E8 => {
                cyc += 33;
                n.fpu_mtc1(14, n.r[2] as u32);
                n.fpu_mtc1(24, n.r[4] as u32);
                n.r[2] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 14, 14);
                n.fpu_mtc1(0, n.r[2] as u32);
                n.fpu_mtc1(2, n.r[15] as u32);
                n.r[3] = ((n.r[14] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[11] as u32);
                n.fpu_w(32, 24, 24);
                n.fpu_s(2, 16, 14, 10);
                n.fpu_mtc1(14, n.r[12] as u32);
                n.fpu_mtc1(4, n.r[16] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(2, 24, 24, 10);
                n.fpu_mtc1(22, n.r[8] as u32);
                n.fpu_s(1, 12, 6, 10);
                n.fpu_mtc1(26, n.r[9] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 20);
                n.fpu_w(32, 8, 8);
                n.fpu_s(0, 0, 0, 2);
                n.fpu_mtc1(2, n.r[3] as u32);
                n.fpu_w(32, 14, 14);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.fpu_s(2, 2, 2, 20);
                n.fpu_s(2, 8, 8, 10);
                n.fpu_s(2, 14, 14, 10);
                n.cycles = cyc; n.pc = 0x802AB168; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab168(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB168 => {
                cyc += 15;
                n.fpu_s(0, 2, 2, 4);
                n.fpu_s(1, 8, 0, 8);
                n.fpu_s(1, 14, 2, 14);
                n.fpu_s(3, 8, 8, 12);
                n.fpu_w(32, 22, 22);
                n.fpu_w(32, 26, 26);
                n.fpu_s(3, 14, 14, 12);
                n.fpu_s(36, 8, 8, 0);
                n.fpu_s(0, 22, 16, 22);
                n.r[11] = n.fpu_mfc1(8);
                n.fpu_s(0, 24, 24, 26);
                n.fpu_s(36, 14, 14, 0);
                n.r[12] = n.fpu_mfc1(14);
                cur_pc = 0x802AB1A0;
            }
            0x802AB1A0 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab1b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB1B0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = ((n.r[8] as u32).wrapping_sub(n.r[23] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[2] as u32);
                n.fpu_mtc1(2, n.r[3] as u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.fpu_w(32, 0, 0);
                n.r[31] = n.r64(n.r[29] as u32);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.fpu_w(32, 2, 2);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.fpu_s(3, 20, 0, 2);
                n.fpu_mtc1(0, n.r[5] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.fpu_w(32, 0, 0);
                n.fpu_s(2, 10, 0, 20);
                n.fpu_mtc1(0, n.r[25] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(0, 10, 10, 0);
                n.fpu_mtc1(0, n.r[9] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(1, 10, 10, 0);
                n.fpu_mtc1(0, n.r[4] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_w(32, 0, 0);
                let j_tgt = n.r[31] as u32;
                n.fpu_s(3, 10, 10, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab234(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB234 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[3] = ((n.r[23] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[3] as u32);
                n.fpu_mtc1(2, n.r[2] as u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.fpu_w(32, 0, 0);
                n.r[31] = n.r64(n.r[29] as u32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.fpu_w(32, 2, 2);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.fpu_s(3, 10, 0, 2);
                n.fpu_mtc1(0, n.r[4] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.fpu_w(32, 0, 0);
                n.fpu_s(2, 20, 0, 10);
                n.fpu_mtc1(0, n.r[9] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(0, 20, 20, 0);
                n.fpu_mtc1(0, n.r[25] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(1, 20, 20, 0);
                n.fpu_mtc1(0, n.r[5] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_w(32, 0, 0);
                let j_tgt = n.r[31] as u32;
                n.fpu_s(3, 20, 20, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab2b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB2B8 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[4] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[4] as u32);
                n.fpu_mtc1(2, n.r[5] as u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.fpu_w(32, 0, 0);
                n.r[31] = n.r64(n.r[29] as u32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.fpu_w(32, 2, 2);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.fpu_s(3, 20, 0, 2);
                n.fpu_mtc1(0, n.r[3] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.fpu_w(32, 0, 0);
                n.fpu_s(2, 10, 0, 20);
                n.fpu_mtc1(0, n.r[23] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(0, 10, 10, 0);
                n.fpu_mtc1(0, n.r[8] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(1, 10, 10, 0);
                n.fpu_mtc1(0, n.r[2] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_w(32, 0, 0);
                let j_tgt = n.r[31] as u32;
                n.fpu_s(3, 10, 10, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab33c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB33C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.r[5] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[5] as u32);
                n.fpu_mtc1(2, n.r[4] as u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.fpu_w(32, 0, 0);
                n.r[31] = n.r64(n.r[29] as u32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.fpu_w(32, 2, 2);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.fpu_s(3, 10, 0, 2);
                n.fpu_mtc1(0, n.r[2] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.fpu_w(32, 0, 0);
                n.fpu_s(2, 20, 0, 10);
                n.fpu_mtc1(0, n.r[8] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(0, 20, 20, 0);
                n.fpu_mtc1(0, n.r[23] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(1, 20, 20, 0);
                n.fpu_mtc1(0, n.r[3] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_w(32, 0, 0);
                let j_tgt = n.r[31] as u32;
                n.fpu_s(3, 20, 20, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AB3C0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[2] = 0x0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD3B8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB3DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab3dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB3DC => {
                cyc += 4;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x802AB408;
                } else {
                    cur_pc = 0x802AB3EC;
                }
            }
            0x802AB3EC => {
                cyc += 3;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] != n.r[4];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AB3DC; return; }
                    cur_pc = 0x802AB3DC;
                } else {
                    cur_pc = 0x802AB3F8;
                }
            }
            0x802AB3F8 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802AB408;
                } else {
                    cur_pc = 0x802AB404;
                }
            }
            0x802AB404 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802AB408;
            }
            0x802AB408 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AB41C => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[6] = 0x0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD3B8)) as i32 as i64 as u64;
                cur_pc = 0x802AB438;
            }
            0x802AB438 => {
                cyc += 4;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB464; return;
                } else {
                    cur_pc = 0x802AB448;
                }
            }
            0x802AB448 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[9] != n.r[24];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AB438; return; }
                    cur_pc = 0x802AB438;
                } else {
                    cur_pc = 0x802AB454;
                }
            }
            0x802AB454 => {
                cyc += 3;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] != n.r[12];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AB438; return; }
                    cur_pc = 0x802AB438;
                } else {
                    cur_pc = 0x802AB460;
                }
            }
            0x802AB460 => {
                cyc += 2;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802AB464; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab464(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB464 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AB478 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                cur_pc = 0x802AB4A0;
            }
            0x802AB4A0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802AB4C4u64;
                n.r[18] = n.r[4];
                n.cycles = cyc; n.pc = 0x802AB50C; return;
            }
            0x802AB4C4 => {
                cyc += 18;
                n.fpu_ldc1(20, n.r[29] as u32);
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_ldc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_ldc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_ldc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab50c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB50C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[18]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD3B8)) as i32 as i64 as u64;
                cur_pc = 0x802AB530;
            }
            0x802AB530 => {
                cyc += 4;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB650; return;
                } else {
                    cur_pc = 0x802AB540;
                }
            }
            0x802AB540 => {
                cyc += 3;
                n.r[7] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[7] != n.r[18];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AB530; return; }
                    cur_pc = 0x802AB530;
                } else {
                    cur_pc = 0x802AB54C;
                }
            }
            0x802AB54C => {
                cyc += 3;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB648; return;
                } else {
                    cur_pc = 0x802AB558;
                }
            }
            0x802AB558 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB5B8; return;
                } else {
                    cur_pc = 0x802AB560;
                }
            }
            0x802AB560 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB5C8; return;
                } else {
                    cur_pc = 0x802AB568;
                }
            }
            0x802AB568 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB5D8; return;
                } else {
                    cur_pc = 0x802AB570;
                }
            }
            0x802AB570 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0xDu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB5E8; return;
                } else {
                    cur_pc = 0x802AB578;
                }
            }
            0x802AB578 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0xEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB5F8; return;
                } else {
                    cur_pc = 0x802AB580;
                }
            }
            0x802AB580 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0xFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB608; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AB588; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab588(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB588 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB618; return;
                } else {
                    cur_pc = 0x802AB590;
                }
            }
            0x802AB590 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0xAu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB628; return;
                } else {
                    cur_pc = 0x802AB598;
                }
            }
            0x802AB598 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x802AB5A8;
                } else {
                    cur_pc = 0x802AB5A0;
                }
            }
            0x802AB5A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB648; return;
                } else {
                    cur_pc = 0x802AB5A8;
                }
            }
            0x802AB5A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB5B0u64;
                n.cycles = cyc; n.pc = 0x802CA34C; return;
            }
            0x802AB5B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB638; return;
                } else {
                    cur_pc = 0x802AB5B8;
                }
            }
            0x802AB5B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB5C0u64;
                n.cycles = cyc; n.pc = 0x802B30F4; return;
            }
            0x802AB5C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB638; return;
                } else {
                    cur_pc = 0x802AB5C8;
                }
            }
            0x802AB5C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB5D0u64;
                n.cycles = cyc; n.pc = 0x802B6100; return;
            }
            0x802AB5D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB638; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AB5D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab5d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB5D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB5E0u64;
                n.cycles = cyc; n.pc = 0x802B4818; return;
            }
            0x802AB5E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB638; return;
                } else {
                    cur_pc = 0x802AB5E8;
                }
            }
            0x802AB5E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB5F0u64;
                n.cycles = cyc; n.pc = 0x802B78F4; return;
            }
            0x802AB5F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB638; return;
                } else {
                    cur_pc = 0x802AB5F8;
                }
            }
            0x802AB5F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB600u64;
                n.cycles = cyc; n.pc = 0x802CBD5C; return;
            }
            0x802AB600 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB638; return;
                } else {
                    cur_pc = 0x802AB608;
                }
            }
            0x802AB608 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB610u64;
                n.cycles = cyc; n.pc = 0x802CCED4; return;
            }
            0x802AB610 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB638; return;
                } else {
                    cur_pc = 0x802AB618;
                }
            }
            0x802AB618 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB620u64;
                n.cycles = cyc; n.pc = 0x802CFC54; return;
            }
            0x802AB620 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB638; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AB628; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab628(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB628 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB630u64;
                n.cycles = cyc; n.pc = 0x802C59B4; return;
            }
            0x802AB630 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802AB638;
                } else {
                    cur_pc = 0x802AB638;
                }
            }
            0x802AB638 => {
                cyc += 3;
                n.r[6] = n.r[18];
                n.r[31] = 0xFFFFFFFF802AB644u64;
                n.r[18] = n.r[9];
                n.cycles = cyc; n.pc = 0x802AB50C; return;
            }
            0x802AB644 => {
                cyc += 2;
                n.r[18] = n.r[6];
                cur_pc = 0x802AB648;
            }
            0x802AB648 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB530; return;
                } else {
                    cur_pc = 0x802AB650;
                }
            }
            0x802AB650 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AB670 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                cur_pc = 0x802AB6A0;
            }
            0x802AB6A0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802AB6C4u64;
                n.r[7] = n.r[4];
                n.cycles = cyc; n.pc = 0x802AB714; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab6c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB6C4 => {
                cyc += 20;
                n.fpu_ldc1(20, n.r[29] as u32);
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_ldc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_ldc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_ldc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AB714 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD3B8)) as i32 as i64 as u64;
                cur_pc = 0x802AB734;
            }
            0x802AB734 => {
                cyc += 4;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB85C; return;
                } else {
                    cur_pc = 0x802AB744;
                }
            }
            0x802AB744 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[9] != n.r[7];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AB734; return; }
                    cur_pc = 0x802AB734;
                } else {
                    cur_pc = 0x802AB750;
                }
            }
            0x802AB750 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AB734; return; }
                    cur_pc = 0x802AB734;
                } else {
                    cur_pc = 0x802AB758;
                }
            }
            0x802AB758 => {
                cyc += 3;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB854; return;
                } else {
                    cur_pc = 0x802AB764;
                }
            }
            0x802AB764 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB7C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AB76C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab76c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB76C => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB7D4; return;
                } else {
                    cur_pc = 0x802AB774;
                }
            }
            0x802AB774 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB7E4; return;
                } else {
                    cur_pc = 0x802AB77C;
                }
            }
            0x802AB77C => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0xDu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB7F4; return;
                } else {
                    cur_pc = 0x802AB784;
                }
            }
            0x802AB784 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0xEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB804; return;
                } else {
                    cur_pc = 0x802AB78C;
                }
            }
            0x802AB78C => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0xFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB814; return;
                } else {
                    cur_pc = 0x802AB794;
                }
            }
            0x802AB794 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB824; return;
                } else {
                    cur_pc = 0x802AB79C;
                }
            }
            0x802AB79C => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0xAu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB834; return;
                } else {
                    cur_pc = 0x802AB7A4;
                }
            }
            0x802AB7A4 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x802AB7B4;
                } else {
                    cur_pc = 0x802AB7AC;
                }
            }
            0x802AB7AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB854; return;
                } else {
                    cur_pc = 0x802AB7B4;
                }
            }
            0x802AB7B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB7BCu64;
                n.cycles = cyc; n.pc = 0x802CA3D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab7bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB7BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB844; return;
                } else {
                    cur_pc = 0x802AB7C4;
                }
            }
            0x802AB7C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB7CCu64;
                n.cycles = cyc; n.pc = 0x802B3180; return;
            }
            0x802AB7CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB844; return;
                } else {
                    cur_pc = 0x802AB7D4;
                }
            }
            0x802AB7D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB7DCu64;
                n.cycles = cyc; n.pc = 0x802B618C; return;
            }
            0x802AB7DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB844; return;
                } else {
                    cur_pc = 0x802AB7E4;
                }
            }
            0x802AB7E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB7ECu64;
                n.cycles = cyc; n.pc = 0x802B48A4; return;
            }
            0x802AB7EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB844; return;
                } else {
                    cur_pc = 0x802AB7F4;
                }
            }
            0x802AB7F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB7FCu64;
                n.cycles = cyc; n.pc = 0x802B7980; return;
            }
            0x802AB7FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB844; return;
                } else {
                    cur_pc = 0x802AB804;
                }
            }
            0x802AB804 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB80Cu64;
                n.cycles = cyc; n.pc = 0x802CBDE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab80c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB80C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802AB844;
                } else {
                    cur_pc = 0x802AB814;
                }
            }
            0x802AB814 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB81Cu64;
                n.cycles = cyc; n.pc = 0x802CCF60; return;
            }
            0x802AB81C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802AB844;
                } else {
                    cur_pc = 0x802AB824;
                }
            }
            0x802AB824 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB82Cu64;
                n.cycles = cyc; n.pc = 0x802CFCE0; return;
            }
            0x802AB82C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802AB844;
                } else {
                    cur_pc = 0x802AB834;
                }
            }
            0x802AB834 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB83Cu64;
                n.cycles = cyc; n.pc = 0x802C5A14; return;
            }
            0x802AB83C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802AB844;
                } else {
                    cur_pc = 0x802AB844;
                }
            }
            0x802AB844 => {
                cyc += 3;
                n.r[10] = n.r[7];
                n.r[31] = 0xFFFFFFFF802AB850u64;
                n.r[7] = n.r[9];
                n.cycles = cyc; n.pc = 0x802AB714; return;
            }
            0x802AB850 => {
                cyc += 2;
                n.r[7] = n.r[10];
                cur_pc = 0x802AB854;
            }
            0x802AB854 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB734; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AB85C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab85c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB85C => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AB878 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.r[31] = 0xFFFFFFFF802AB8A8u64;
                n.r[18] = n.r[4];
                n.cycles = cyc; n.pc = 0x802AB8D8; return;
            }
            0x802AB8A8 => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[2] = n.r[8];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AB8D8 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[9]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[19]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD3B8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB8FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab8fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB8FC => {
                cyc += 4;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB980; return;
                } else {
                    cur_pc = 0x802AB90C;
                }
            }
            0x802AB90C => {
                cyc += 5;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[10] == n.r[18];
                if b_taken {
                    cur_pc = 0x802AB938;
                } else {
                    cur_pc = 0x802AB920;
                }
            }
            0x802AB920 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[18];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB978; return;
                } else {
                    cur_pc = 0x802AB928;
                }
            }
            0x802AB928 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[18];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB978; return;
                } else {
                    cur_pc = 0x802AB930;
                }
            }
            0x802AB930 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB970; return;
                } else {
                    cur_pc = 0x802AB938;
                }
            }
            0x802AB938 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[18];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB978; return;
                } else {
                    cur_pc = 0x802AB940;
                }
            }
            0x802AB940 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[18];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB978; return;
                } else {
                    cur_pc = 0x802AB948;
                }
            }
            0x802AB948 => {
                cyc += 4;
                n.r[19] = n.r[18];
                n.r[18] = n.r8(n.r[9] as u32) as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB96C; return;
                } else {
                    cur_pc = 0x802AB958;
                }
            }
            0x802AB958 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB960u64;
                n.cycles = cyc; n.pc = 0x802AB8D8; return;
            }
            0x802AB960 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB984; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AB96C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab96c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB96C => {
                cyc += 2;
                n.r[18] = n.r[19];
                cur_pc = 0x802AB970;
            }
            0x802AB970 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AB8FC; return;
                } else {
                    cur_pc = 0x802AB978;
                }
            }
            0x802AB978 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802AB984;
                } else {
                    cur_pc = 0x802AB980;
                }
            }
            0x802AB980 => {
                cyc += 2;
                n.r[8] = 0x0u64;
                cur_pc = 0x802AB984;
            }
            0x802AB984 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AB9A4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802AB9B4u64;
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802AB9B4 => {
                cyc += 5;
                n.r[15] = n.r[11];
                n.r[16] = n.r[12];
                n.r[8] = n.r[17];
                n.r[31] = 0xFFFFFFFF802AB9C8u64;
                n.r[9] = n.r[18];
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802AB9C8 => {
                cyc += 3;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AB9D4u64;
                n.r[20] = n.r[6];
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802AB9D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AB9DCu64;
                n.cycles = cyc; n.pc = 0x802ABB1C; return;
            }
            0x802AB9DC => {
                cyc += 3;
                n.r[1] = if (n.r[22] as i64) < (1025i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABA64; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AB9E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ab9e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AB9E8 => {
                cyc += 6;
                n.r[21] = n.r16(n.r[6] as u32) as u64;
                n.r[2] = 0x0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802ABA04;
                } else {
                    cur_pc = 0x802ABA00;
                }
            }
            0x802ABA00 => {
                cyc += 2;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802ABA04;
            }
            0x802ABA04 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFD3E8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802ABA14u64;
                n.w16(n.r[20] as u32, n.r[21] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802ABA14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802ABA1Cu64;
                n.cycles = cyc; n.pc = 0x802ABB1C; return;
            }
            0x802ABA1C => {
                cyc += 4;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[1] = if (n.r[22] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABA64; return;
                } else {
                    cur_pc = 0x802ABA2C;
                }
            }
            0x802ABA2C => {
                cyc += 6;
                n.r[21] = n.r16(n.r[6] as u32) as u64;
                n.r[2] = 0x0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802ABA48;
                } else {
                    cur_pc = 0x802ABA44;
                }
            }
            0x802ABA44 => {
                cyc += 2;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802ABA48;
            }
            0x802ABA48 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFD3E8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802ABA58u64;
                n.w16(n.r[20] as u32, n.r[21] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802ABA58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802ABA60u64;
                n.cycles = cyc; n.pc = 0x802ABB1C; return;
            }
            0x802ABA60 => {
                cyc += 2;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABA64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aba64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABA64 => {
                cyc += 5;
                n.r[4] = n.r16(n.r[6] as u32) as u64;
                n.r[8] = ((n.r[4] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802ABA7C;
                } else {
                    cur_pc = 0x802ABA78;
                }
            }
            0x802ABA78 => {
                cyc += 2;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802ABA7C;
            }
            0x802ABA7C => {
                cyc += 5;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFD3E8)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[8] as u16);
                n.r[31] = 0xFFFFFFFF802ABA90u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802ABA90 => {
                cyc += 4;
                n.r[9] = ((n.r[4] as u32).wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[18] = ((n.r[14] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802ABAA4;
                } else {
                    cur_pc = 0x802ABAA0;
                }
            }
            0x802ABAA0 => {
                cyc += 2;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802ABAA4;
            }
            0x802ABAA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802ABAACu64;
                n.w16(n.r[20] as u32, n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802ABAAC => {
                cyc += 8;
                n.r[19] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[14] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[17] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802ABAD0;
                } else {
                    cur_pc = 0x802ABACC;
                }
            }
            0x802ABACC => {
                cyc += 2;
                n.r[17] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802ABAD0;
            }
            0x802ABAD0 => {
                cyc += 2;
                let b_taken = (n.r[18] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABADC; return;
                } else {
                    cur_pc = 0x802ABAD8;
                }
            }
            0x802ABAD8 => {
                cyc += 2;
                n.r[18] = (0u32.wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABADC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802abadc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABADC => {
                cyc += 3;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[19] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802ABAEC;
                } else {
                    cur_pc = 0x802ABAE8;
                }
            }
            0x802ABAE8 => {
                cyc += 2;
                n.r[19] = (0u32.wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802ABAEC;
            }
            0x802ABAEC => {
                cyc += 2;
                let b_taken = (n.r[20] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802ABAF8;
                } else {
                    cur_pc = 0x802ABAF4;
                }
            }
            0x802ABAF4 => {
                cyc += 2;
                n.r[20] = (0u32.wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802ABAF8;
            }
            0x802ABAF8 => {
                cyc += 4;
                n.r[19] = ((n.r[19] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[17] as i64) < (n.r[19] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802ABB0C;
                } else {
                    cur_pc = 0x802ABB08;
                }
            }
            0x802ABB08 => {
                cyc += 2;
                n.r[8] = n.r[9];
                cur_pc = 0x802ABB0C;
            }
            0x802ABB0C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ABB1C => {
                cyc += 9;
                n.r[19] = ((n.r[11] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[19] as i64, n.r[19] as i64);
                n.r[20] = ((n.r[12] as u32).wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[16] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0x47800000u64;
                n.cycles = cyc; n.pc = 0x802ABB3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802abb3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABB3C => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[19] = n.lo;
                n.dmult(n.r[20] as i64, n.r[20] as i64);
                n.r[20] = n.lo;
                n.r[19] = n.r[19].wrapping_add(n.r[20]);
                n.fpu_dmtc1(0, n.r[19]);
                n.r[19] = ((n.r[17] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[19] as i64, n.r[19] as i64);
                n.r[20] = ((n.r[18] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_l(32, 0, 0);
                n.fpu_s(4, 0, 0, 0);
                n.r[19] = n.lo;
                n.dmult(n.r[20] as i64, n.r[20] as i64);
                n.r[20] = n.lo;
                n.r[19] = n.r[19].wrapping_add(n.r[20]);
                n.fpu_dmtc1(2, n.r[19]);
                n.fpu_l(32, 2, 2);
                cur_pc = 0x802ABB9C;
            }
            0x802ABB9C => {
                cyc += 9;
                n.fpu_s(4, 2, 2, 0);
                n.fpu_s(3, 2, 2, 4);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0x10000u64;
                n.fpu_s(3, 2, 2, 0);
                n.fpu_s(2, 2, 2, 4);
                n.fpu_s(36, 2, 2, 0);
                n.r[3] = n.fpu_mfc1(2);
                cur_pc = 0x802ABBBC;
            }
            0x802ABBBC => {
                cyc += 4;
                n.r[1] = if (n.r[3] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802ABBD0;
                } else {
                    cur_pc = 0x802ABBCC;
                }
            }
            0x802ABBCC => {
                cyc += 2;
                n.r[3] = 0xFFFFu64;
                cur_pc = 0x802ABBD0;
            }
            0x802ABBD0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802ABBD8u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802abbd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABBD8 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[22] = ((n.r[30] as u32) >> 3) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ABBEC => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBC10)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802ABC10;
            }
            0x802ABC10 => {
                cyc += 3;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                let b_taken = n.r[12] == n.r[2];
                if b_taken {
                    cur_pc = 0x802ABC28;
                } else {
                    cur_pc = 0x802ABC1C;
                }
            }
            0x802ABC1C => {
                cyc += 3;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0xC)) as u64;
                let b_taken = n.r[12] != n.r[8];
                if b_taken {
                    n.r[11] = ((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802ABC10; return; }
                    cur_pc = 0x802ABC10;
                } else {
                    cur_pc = 0x802ABC28;
                }
            }
            0x802ABC28 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABC6C; return;
                } else {
                    cur_pc = 0x802ABC30;
                }
            }
            0x802ABC30 => {
                cyc += 6;
                n.r[2] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[3] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[4] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[9] as u32).wrapping_add(0x6)) as u64;
                n.r[31] = 0xFFFFFFFF802ABC48u64;
                n.r[6] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA890; return;
            }
            0x802ABC48 => {
                cyc += 9;
                n.r[5] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[2] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[3] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x8), n.r[4] as u32);
                n.w8((n.r[11] as u32).wrapping_add(0xC), n.r[8] as u8);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802ABC28; return; }
                    cur_pc = 0x802ABC28;
                } else {
                    n.cycles = cyc; n.pc = 0x802ABC6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802abc6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABC6C => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ABC88 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[5]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBC10)) as i32 as i64 as u64;
                cur_pc = 0x802ABC9C;
            }
            0x802ABC9C => {
                cyc += 3;
                n.r[5] = n.r8((n.r[4] as u32).wrapping_add(0xC)) as u64;
                let b_taken = n.r[5] != n.r[2];
                if b_taken {
                    n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802ABC9C; return; }
                    cur_pc = 0x802ABC9C;
                } else {
                    cur_pc = 0x802ABCA8;
                }
            }
            0x802ABCA8 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802ABCC8;
                } else {
                    cur_pc = 0x802ABCB4;
                }
            }
            0x802ABCB4 => {
                cyc += 6;
                n.r[5] = 0x10u64;
                n.multu(n.r[3] as u32, n.r[5] as u32);
                n.r[3] = n.lo;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802ABCC8;
            }
            0x802ABCC8 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802abcdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABCDC => {
                cyc += 30;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[14]);
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[14] as i64, n.r[14] as i64);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[15]);
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[16]);
                n.r[16] = ((n.r[16] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[14] = n.lo;
                n.dmult(n.r[15] as i64, n.r[15] as i64);
                n.r[15] = n.lo;
                n.r[14] = n.r[14].wrapping_add(n.r[15]);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.dmult(n.r[16] as i64, n.r[16] as i64);
                n.r[16] = n.lo;
                n.r[14] = n.r[14].wrapping_add(n.r[16]);
                n.fpu_dmtc1(0, n.r[14]);
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.fpu_l(33, 0, 0);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_d(4, 0, 0, 0);
                n.fpu_d(37, 0, 0, 0);
                n.r[17] = n.fpu_dmfc1(0);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ABD54 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDFD4)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDFD8)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                cur_pc = 0x802ABD70;
            }
            0x802ABD70 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABEA0; return;
                } else {
                    cur_pc = 0x802ABD78;
                }
            }
            0x802ABD78 => {
                cyc += 4;
                n.r[14] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802ABD88u64;
                n.r[16] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802abd88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABD88 => {
                cyc += 4;
                n.r[18] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[18] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABE98; return;
                } else {
                    cur_pc = 0x802ABD98;
                }
            }
            0x802ABD98 => {
                cyc += 3;
                n.r[19] = n.r8((n.r[2] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[19] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABE98; return;
                } else {
                    cur_pc = 0x802ABDA4;
                }
            }
            0x802ABDA4 => {
                cyc += 3;
                n.r[19] = n.r8((n.r[2] as u32).wrapping_add(0x13)) as u64;
                n.r[20] = ((n.r[2] as u32).wrapping_add(0x15)) as i32 as i64 as u64;
                cur_pc = 0x802ABDAC;
            }
            0x802ABDAC => {
                cyc += 2;
                let b_taken = n.r[19] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABE98; return;
                } else {
                    cur_pc = 0x802ABDB4;
                }
            }
            0x802ABDB4 => {
                cyc += 3;
                n.r[21] = n.r8(n.r[20] as u32) as u64;
                let b_taken = n.r[7] == n.r[21];
                if b_taken {
                    cur_pc = 0x802ABDCC;
                } else {
                    cur_pc = 0x802ABDC0;
                }
            }
            0x802ABDC0 => {
                cyc += 3;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802ABDAC; return; }
                    cur_pc = 0x802ABDAC;
                } else {
                    cur_pc = 0x802ABDCC;
                }
            }
            0x802ABDCC => {
                cyc += 3;
                n.r[19] = n.r8((n.r[2] as u32).wrapping_add(0x14)) as u64;
                let b_taken = n.r[19] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABE3C; return;
                } else {
                    cur_pc = 0x802ABDD8;
                }
            }
            0x802ABDD8 => {
                cyc += 4;
                n.r[19] = n.r8((n.r[2] as u32).wrapping_add(0x10)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[19] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABE34; return;
                } else {
                    cur_pc = 0x802ABDE8;
                }
            }
            0x802ABDE8 => {
                cyc += 15;
                n.r[21] = 0xFFFFFFFF80360000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x4A6E)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                n.r[22] = 0xFFu64;
                n.r[22] = ((n.r[22] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.multu(n.r[22] as u32, n.r[17] as u32);
                n.r[17] = n.lo;
                n.divu(n.r[17] as u32, n.r[18] as u32);
                n.r[17] = n.lo;
                n.r[17] = n.lo;
                n.r[22] = ((n.r[22] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[18] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABE28; return;
                } else {
                    cur_pc = 0x802ABE24;
                }
            }
            0x802ABE24 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802ABE24); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802abe28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABE28 => {
                cyc += 3;
                n.r[22] = ((n.r[22] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802ABEAC;
                } else {
                    cur_pc = 0x802ABE34;
                }
            }
            0x802ABE34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[22] = 0xFFu64;
                if b_taken {
                    cur_pc = 0x802ABEAC;
                } else {
                    cur_pc = 0x802ABE3C;
                }
            }
            0x802ABE3C => {
                cyc += 4;
                n.r[20] = n.r8((n.r[2] as u32).wrapping_add(0x10)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[20] == n.r[1];
                if b_taken {
                    cur_pc = 0x802ABE90;
                } else {
                    cur_pc = 0x802ABE4C;
                }
            }
            0x802ABE4C => {
                cyc += 14;
                n.r[21] = 0xFFFFFFFF80360000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x4A6E)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                n.multu(n.r[21] as u32, n.r[17] as u32);
                n.r[17] = n.lo;
                n.divu(n.r[17] as u32, n.r[18] as u32);
                n.r[17] = n.lo;
                n.r[17] = n.lo;
                n.r[22] = ((n.r[19] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[18] != 0u64;
                if b_taken {
                    cur_pc = 0x802ABE88;
                } else {
                    cur_pc = 0x802ABE84;
                }
            }
            0x802ABE84 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802ABE84); return;
            }
            0x802ABE88 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802ABEAC;
                } else {
                    cur_pc = 0x802ABE90;
                }
            }
            0x802ABE90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[22] = n.r[19];
                if b_taken {
                    cur_pc = 0x802ABEAC;
                } else {
                    cur_pc = 0x802ABE98;
                }
            }
            0x802ABE98 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABD70; return;
                } else {
                    cur_pc = 0x802ABEA0;
                }
            }
            0x802ABEA0 => {
                cyc += 4;
                n.r[22] = 0xFFFFFFFF80360000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x4A6E)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                cur_pc = 0x802ABEAC;
            }
            0x802ABEAC => {
                cyc += 3;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABEB4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802abeb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABEB4 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[7];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802ABEB4; return; }
                    cur_pc = 0x802ABEB4;
                } else {
                    cur_pc = 0x802ABEC4;
                }
            }
            0x802ABEC4 => {
                cyc += 6;
                n.w32((n.r[8] as u32).wrapping_sub(0x14), n.r[22] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFF8C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ABEDC => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[10] = n.r[5];
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[8] = n.r[4];
                n.r[9] = n.r[6];
                n.r[5] = 0x0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                cur_pc = 0x802ABF28;
            }
            0x802ABF28 => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABF94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802ABF30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802abf30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABF30 => {
                cyc += 14;
                n.r[16] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[19] = n.r16((n.r[3] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[20] = n.r16((n.r[3] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[17] = n.r16(n.r[3] as u32) as i16 as i64 as u64;
                n.r[22] = n.r16((n.r[3] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32) << 5) as i32 as i64 as u64;
                n.r[23] = n.r[20];
                n.r[25] = n.r[19];
                n.r[17] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802ABF68u64;
                n.r[22] = ((n.r[22] as u32) << 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA5E0; return;
            }
            0x802ABF68 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802ABF84;
                } else {
                    cur_pc = 0x802ABF70;
                }
            }
            0x802ABF70 => {
                cyc += 3;
                n.r[23] = n.r[17];
                n.r[31] = 0xFFFFFFFF802ABF7Cu64;
                n.r[25] = n.r[22];
                n.cycles = cyc; n.pc = 0x802AA5E0; return;
            }
            0x802ABF7C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802ABF8C;
                } else {
                    cur_pc = 0x802ABF84;
                }
            }
            0x802ABF84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802ABF8Cu64;
                n.cycles = cyc; n.pc = 0x802ABFC8; return;
            }
            0x802ABF8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABF28; return;
                } else {
                    cur_pc = 0x802ABF94;
                }
            }
            0x802ABF94 => {
                cyc += 13;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[2] = n.r[5];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802abfc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ABFC8 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[15]);
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[3] = 0x5F50000u64;
                n.r[3] = n.r[3] | 0xE0FFu64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802ABFF0;
            }
            0x802ABFF0 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[30];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC0A8; return;
                } else {
                    cur_pc = 0x802ABFF8;
                }
            }
            0x802ABFF8 => {
                cyc += 3;
                n.r[17] = n.r8((n.r[15] as u32).wrapping_add(0x13)) as u64;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC0A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AC004; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

