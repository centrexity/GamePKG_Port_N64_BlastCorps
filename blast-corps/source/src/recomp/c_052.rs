// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8024F048 {
            if v_pc < 0x8024E890 {
                if v_pc < 0x8024E45C {
                    if v_pc < 0x8024E218 {
                        if v_pc >= 0x8024E000 && v_pc <= 0x8024E0A0 { f_8024e000(n); }
                        else                         if v_pc >= 0x8024E0B4 && v_pc <= 0x8024E160 { f_8024e0b4(n); }
                        else                         if v_pc >= 0x8024E168 && v_pc <= 0x8024E210 { f_8024e168(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024E218 && v_pc <= 0x8024E2B0 { f_8024e218(n); }
                        else                         if v_pc >= 0x8024E2B8 && v_pc <= 0x8024E350 { f_8024e2b8(n); }
                        else                         if v_pc >= 0x8024E360 && v_pc <= 0x8024E3C0 { f_8024e360(n); }
                        else                         if v_pc >= 0x8024E3C4 && v_pc <= 0x8024E440 { f_8024e3c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024E628 {
                        if v_pc >= 0x8024E45C && v_pc <= 0x8024E4C4 { f_8024e45c(n); }
                        else                         if v_pc >= 0x8024E4F4 && v_pc <= 0x8024E520 { f_8024e4f4(n); }
                        else                         if v_pc >= 0x8024E528 && v_pc <= 0x8024E5A0 { f_8024e528(n); }
                        else                         if v_pc >= 0x8024E5A8 && v_pc <= 0x8024E620 { f_8024e5a8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024E628 && v_pc <= 0x8024E6A8 { f_8024e628(n); }
                        else                         if v_pc >= 0x8024E6C4 && v_pc <= 0x8024E754 { f_8024e6c4(n); }
                        else                         if v_pc >= 0x8024E760 && v_pc <= 0x8024E7E0 { f_8024e760(n); }
                        else                         if v_pc >= 0x8024E7F0 && v_pc <= 0x8024E880 { f_8024e7f0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8024EC84 {
                    if v_pc < 0x8024EA88 {
                        if v_pc >= 0x8024E890 && v_pc <= 0x8024E890 { f_8024e890(n); }
                        else                         if v_pc >= 0x8024E8E8 && v_pc <= 0x8024E968 { f_8024e8e8(n); }
                        else                         if v_pc >= 0x8024E97C && v_pc <= 0x8024E9EC { f_8024e97c(n); }
                        else                         if v_pc >= 0x8024EA00 && v_pc <= 0x8024EA74 { f_8024ea00(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024EA88 && v_pc <= 0x8024EAF8 { f_8024ea88(n); }
                        else                         if v_pc >= 0x8024EB0C && v_pc <= 0x8024EB78 { f_8024eb0c(n); }
                        else                         if v_pc >= 0x8024EB84 && v_pc <= 0x8024EB84 { f_8024eb84(n); }
                        else                         if v_pc >= 0x8024EC04 && v_pc <= 0x8024EC04 { f_8024ec04(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024EE48 {
                        if v_pc >= 0x8024EC84 && v_pc <= 0x8024EC84 { f_8024ec84(n); }
                        else                         if v_pc >= 0x8024ECC8 && v_pc <= 0x8024ECC8 { f_8024ecc8(n); }
                        else                         if v_pc >= 0x8024ED48 && v_pc <= 0x8024ED48 { f_8024ed48(n); }
                        else                         if v_pc >= 0x8024EDC8 && v_pc <= 0x8024EE20 { f_8024edc8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024EE48 && v_pc <= 0x8024EEA0 { f_8024ee48(n); }
                        else                         if v_pc >= 0x8024EEC8 && v_pc <= 0x8024EF20 { f_8024eec8(n); }
                        else                         if v_pc >= 0x8024EF48 && v_pc <= 0x8024EFA0 { f_8024ef48(n); }
                        else                         if v_pc >= 0x8024EFC8 && v_pc <= 0x8024F020 { f_8024efc8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8024F790 {
                if v_pc < 0x8024F3B4 {
                    if v_pc < 0x8024F1C8 {
                        if v_pc >= 0x8024F048 && v_pc <= 0x8024F0A0 { f_8024f048(n); }
                        else                         if v_pc >= 0x8024F0C8 && v_pc <= 0x8024F120 { f_8024f0c8(n); }
                        else                         if v_pc >= 0x8024F148 && v_pc <= 0x8024F1A0 { f_8024f148(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024F1C8 && v_pc <= 0x8024F220 { f_8024f1c8(n); }
                        else                         if v_pc >= 0x8024F248 && v_pc <= 0x8024F2BC { f_8024f248(n); }
                        else                         if v_pc >= 0x8024F2D0 && v_pc <= 0x8024F300 { f_8024f2d0(n); }
                        else                         if v_pc >= 0x8024F334 && v_pc <= 0x8024F380 { f_8024f334(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024F5A0 {
                        if v_pc >= 0x8024F3B4 && v_pc <= 0x8024F43C { f_8024f3b4(n); }
                        else                         if v_pc >= 0x8024F450 && v_pc <= 0x8024F4A4 { f_8024f450(n); }
                        else                         if v_pc >= 0x8024F4C8 && v_pc <= 0x8024F500 { f_8024f4c8(n); }
                        else                         if v_pc >= 0x8024F520 && v_pc <= 0x8024F520 { f_8024f520(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024F5A0 && v_pc <= 0x8024F5A0 { f_8024f5a0(n); }
                        else                         if v_pc >= 0x8024F620 && v_pc <= 0x8024F6A0 { f_8024f620(n); }
                        else                         if v_pc >= 0x8024F6C0 && v_pc <= 0x8024F704 { f_8024f6c0(n); }
                        else                         if v_pc >= 0x8024F710 && v_pc <= 0x8024F710 { f_8024f710(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8024FB80 {
                    if v_pc < 0x8024F990 {
                        if v_pc >= 0x8024F790 && v_pc <= 0x8024F790 { f_8024f790(n); }
                        else                         if v_pc >= 0x8024F810 && v_pc <= 0x8024F810 { f_8024f810(n); }
                        else                         if v_pc >= 0x8024F890 && v_pc <= 0x8024F890 { f_8024f890(n); }
                        else                         if v_pc >= 0x8024F910 && v_pc <= 0x8024F910 { f_8024f910(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024F990 && v_pc <= 0x8024F990 { f_8024f990(n); }
                        else                         if v_pc >= 0x8024FA10 && v_pc <= 0x8024FA90 { f_8024fa10(n); }
                        else                         if v_pc >= 0x8024FAA4 && v_pc <= 0x8024FAA4 { f_8024faa4(n); }
                        else                         if v_pc >= 0x8024FB00 && v_pc <= 0x8024FB00 { f_8024fb00(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024FE00 {
                        if v_pc >= 0x8024FB80 && v_pc <= 0x8024FC00 { f_8024fb80(n); }
                        else                         if v_pc >= 0x8024FC2C && v_pc <= 0x8024FCA8 { f_8024fc2c(n); }
                        else                         if v_pc >= 0x8024FCC4 && v_pc <= 0x8024FD3C { f_8024fcc4(n); }
                        else                         if v_pc >= 0x8024FD6C && v_pc <= 0x8024FDF8 { f_8024fd6c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024FE00 && v_pc <= 0x8024FE60 { f_8024fe00(n); }
                        else                         if v_pc >= 0x8024FEA8 && v_pc <= 0x8024FEFC { f_8024fea8(n); }
                        else                         if v_pc >= 0x8024FF04 && v_pc <= 0x8024FF7C { f_8024ff04(n); }
                        else                         if v_pc >= 0x8024FF84 && v_pc <= 0x8024FFF4 { f_8024ff84(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8024E000 || nxt > 0x8024FFF4 { return; }
    }
}

pub fn f_8024e000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E000 => {
                cyc += 26;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[8] = 0x18u64;
                n.r[9] = 0x14u64;
                n.r[10] = 0xFu64;
                n.r[11] = 0xFu64;
                n.r[25] = 0x1u64;
                n.r[12] = 0xFFu64;
                n.r[13] = 0xFFu64;
                n.r[24] = 0xFFu64;
                n.r[14] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4910)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8264)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF8024E068u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x8024E068 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & 0x440u64;
                if b_taken {
                    cur_pc = 0x8024E0A0;
                } else {
                    cur_pc = 0x8024E084;
                }
            }
            0x8024E084 => {
                cyc += 2;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x8024E0A0;
                } else {
                    cur_pc = 0x8024E08C;
                }
            }
            0x8024E08C => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x26u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E144; return;
                } else {
                    cur_pc = 0x8024E0A0;
                }
            }
            0x8024E0A0 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E144; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E0B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e0b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E0B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024E0BCu64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x8024E0BC => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x8024E144;
                } else {
                    cur_pc = 0x8024E0C4;
                }
            }
            0x8024E0C4 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[13] & 0x440u64;
                if b_taken {
                    cur_pc = 0x8024E0E8;
                } else {
                    cur_pc = 0x8024E0E0;
                }
            }
            0x8024E0E0 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8024E124;
                } else {
                    cur_pc = 0x8024E0E8;
                }
            }
            0x8024E0E8 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x8024E124;
                } else {
                    cur_pc = 0x8024E0FC;
                }
            }
            0x8024E0FC => {
                cyc += 8;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x12u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x5580)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024E11Cu64;
                n.r[7] = 0x108u64;
                n.cycles = cyc; n.pc = 0x80274B40; return;
            }
            0x8024E11C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024E144;
                } else {
                    cur_pc = 0x8024E124;
                }
            }
            0x8024E124 => {
                cyc += 8;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x12u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x5580)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024E144u64;
                n.r[7] = 0x18u64;
                n.cycles = cyc; n.pc = 0x80274B40; return;
            }
            0x8024E144 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x104u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E168; return;
                } else {
                    cur_pc = 0x8024E160;
                }
            }
            0x8024E160 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E198; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E168; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e168(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E168 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4410)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8024E198;
                } else {
                    cur_pc = 0x8024E178;
                }
            }
            0x8024E178 => {
                cyc += 8;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xBEu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x4A86)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024E198u64;
                n.r[7] = 0x108u64;
                n.cycles = cyc; n.pc = 0x80274B40; return;
            }
            0x8024E198 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & 0x104u64;
                if b_taken {
                    cur_pc = 0x8024E1BC;
                } else {
                    cur_pc = 0x8024E1B4;
                }
            }
            0x8024E1B4 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8024E1E8;
                } else {
                    cur_pc = 0x8024E1BC;
                }
            }
            0x8024E1BC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024E1E8;
                } else {
                    cur_pc = 0x8024E1D0;
                }
            }
            0x8024E1D0 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8024E1E8;
                } else {
                    cur_pc = 0x8024E1E0;
                }
            }
            0x8024E1E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024E1E8u64;
                n.cycles = cyc; n.pc = 0x80285CC0; return;
            }
            0x8024E1E8 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E264; return;
                } else {
                    cur_pc = 0x8024E1F8;
                }
            }
            0x8024E1F8 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E264; return;
                } else {
                    cur_pc = 0x8024E210;
                }
            }
            0x8024E210 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E264; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E218; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e218(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E218 => {
                cyc += 19;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF8024E264u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80282C80; return;
            }
            0x8024E264 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x706C)) as u64;
                n.r[11] = n.r[10] & 0x81u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E340; return;
                } else {
                    cur_pc = 0x8024E290;
                }
            }
            0x8024E290 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E340; return;
                } else {
                    cur_pc = 0x8024E2A8;
                }
            }
            0x8024E2A8 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                n.r[1] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E340; return;
                } else {
                    cur_pc = 0x8024E2B0;
                }
            }
            0x8024E2B0 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E300; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E2B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e2b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E2B8 => {
                cyc += 9;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[8] as u32).wrapping_add(0x4A)) as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8024E2F4;
                } else {
                    cur_pc = 0x8024E2DC;
                }
            }
            0x8024E2DC => {
                cyc += 4;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x4A)) as u64;
                n.r[1] = if (n.r[10] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8024E2F4;
                } else {
                    cur_pc = 0x8024E2EC;
                }
            }
            0x8024E2EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8024E2F8;
                } else {
                    cur_pc = 0x8024E2F4;
                }
            }
            0x8024E2F4 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8024E2F8;
            }
            0x8024E2F8 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8024E340;
                } else {
                    cur_pc = 0x8024E300;
                }
            }
            0x8024E300 => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF8024E340u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8028376C; return;
            }
            0x8024E340 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E360; return;
                } else {
                    cur_pc = 0x8024E350;
                }
            }
            0x8024E350 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E4B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E360; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e360(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E360 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[14] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8024E388;
                } else {
                    cur_pc = 0x8024E37C;
                }
            }
            0x8024E37C => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E3D8; return;
                } else {
                    cur_pc = 0x8024E388;
                }
            }
            0x8024E388 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x8024E398;
                } else {
                    cur_pc = 0x8024E390;
                }
            }
            0x8024E390 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E400; return;
                } else {
                    cur_pc = 0x8024E398;
                }
            }
            0x8024E398 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x8024E3A8;
                } else {
                    cur_pc = 0x8024E3A0;
                }
            }
            0x8024E3A0 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E3D8; return;
                } else {
                    cur_pc = 0x8024E3A8;
                }
            }
            0x8024E3A8 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x200u64;
                if b_taken {
                    cur_pc = 0x8024E3B8;
                } else {
                    cur_pc = 0x8024E3B0;
                }
            }
            0x8024E3B0 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E3D8; return;
                } else {
                    cur_pc = 0x8024E3B8;
                }
            }
            0x8024E3B8 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E3C4; return;
                } else {
                    cur_pc = 0x8024E3C0;
                }
            }
            0x8024E3C0 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E400; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E3C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e3c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E3C4 => {
                cyc += 2;
                n.r[1] = 0x1000u64;
                cur_pc = 0x8024E3C8;
            }
            0x8024E3C8 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E4B8; return;
                } else {
                    cur_pc = 0x8024E3D0;
                }
            }
            0x8024E3D0 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E4B8; return;
                } else {
                    cur_pc = 0x8024E3D8;
                }
            }
            0x8024E3D8 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024E3ECu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025E2CC; return;
            }
            0x8024E3EC => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024E400u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025E67C; return;
            }
            0x8024E400 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8024E440;
                } else {
                    cur_pc = 0x8024E410;
                }
            }
            0x8024E410 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x8024E440;
                } else {
                    cur_pc = 0x8024E420;
                }
            }
            0x8024E420 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x43D9)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8024E440;
                } else {
                    cur_pc = 0x8024E430;
                }
            }
            0x8024E430 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43DA)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E4B8; return;
                } else {
                    cur_pc = 0x8024E440;
                }
            }
            0x8024E440 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[13] & 0x144u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E464; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E45C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e45c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E45C => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8024E4B8;
                } else {
                    cur_pc = 0x8024E464;
                }
            }
            0x8024E464 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024E46Cu64;
                n.r[4] = 0x32u64;
                n.cycles = cyc; n.pc = 0x802A45D4; return;
            }
            0x8024E46C => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x8024E4A4;
                } else {
                    cur_pc = 0x8024E484;
                }
            }
            0x8024E484 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024E4A4;
                } else {
                    cur_pc = 0x8024E48C;
                }
            }
            0x8024E48C => {
                cyc += 6;
                n.r[8] = 0x0u64;
                n.r[9] = 0x400u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x8024E4B8;
                } else {
                    cur_pc = 0x8024E4A4;
                }
            }
            0x8024E4A4 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x0u64;
                n.r[11] = 0x200u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                cur_pc = 0x8024E4B8;
            }
            0x8024E4B8 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024E4C4u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80259C24; return;
            }
            0x8024E4C4 => {
                cyc += 12;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1AC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFB750)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as i32) >> 3) as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e4f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E4F4 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x150), n.r[6] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x153)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E528; return;
                } else {
                    cur_pc = 0x8024E520;
                }
            }
            0x8024E520 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x506C), 0u32);
                n.cycles = cyc; n.pc = 0x8024E528; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e528(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E528 => {
                cyc += 31;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x1301u64;
                n.r[24] = 0x80000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB6000000u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[9] as u32);
                cur_pc = 0x8024E5A0;
            }
            0x8024E5A0 => {
                cyc += 3;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024E5A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e5a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E5A8 => {
                cyc += 31;
                n.r[11] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[13] = 0x100000u64;
                n.r[13] = n.r[13] | 0x2204u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBB000000u64;
                n.r[25] = n.r[25] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFC120000u64;
                n.r[13] = n.r[13] | 0x1824u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[24] as u32);
                cur_pc = 0x8024E620;
            }
            0x8024E620 => {
                cyc += 3;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024E628; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e628(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E628 => {
                cyc += 31;
                n.r[15] = 0xFFFFFFFFFF330000u64;
                n.r[15] = n.r[15] | 0xFFFFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBA000000u64;
                n.r[9] = n.r[9] | 0xC02u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = 0x2000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[25] = 0x500000u64;
                n.r[25] = n.r[25] | 0x4340u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x8024E6A0;
            }
            0x8024E6A0 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                cur_pc = 0x8024E6A8;
            }
            0x8024E6A8 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x49E8)) as i32 as i64 as u64;
                n.r[9] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[9];
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E70C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E6C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e6c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E6C4 => {
                cyc += 6;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x49EC)) as u64;
                n.r[10] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[10];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8024E70C;
                } else {
                    cur_pc = 0x8024E6DC;
                }
            }
            0x8024E6DC => {
                cyc += 13;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0u64;
                n.r[16] = 0x0u64;
                n.r[1] = 0x0u64;
                n.r[15] = n.r[13] & 0x1801u64;
                n.r[16] = n.r[16] ^ n.r[15];
                n.r[1] = n.r[1] ^ n.r[14];
                n.r[16] = n.r[16] | n.r[1];
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[16] = if 0u64 < n.r[16] { 1 } else { 0 };
                cur_pc = 0x8024E70C;
            }
            0x8024E70C => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x133), n.r[16] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x140), 0u32);
                let b_taken = n.r[11] == n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F500; return;
                } else {
                    cur_pc = 0x8024E72C;
                }
            }
            0x8024E72C => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x1022)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E760; return;
                } else {
                    cur_pc = 0x8024E754;
                }
            }
            0x8024E754 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x133)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F4C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E760; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e760(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E760 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[24] as u32).wrapping_add(0x1022)) as u64;
                n.r[1] = 0xFEu64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F4C8; return;
                } else {
                    cur_pc = 0x8024E78C;
                }
            }
            0x8024E78C => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024E7A4;
                } else {
                    cur_pc = 0x8024E794;
                }
            }
            0x8024E794 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x901)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F4C8; return;
                } else {
                    cur_pc = 0x8024E7A4;
                }
            }
            0x8024E7A4 => {
                cyc += 11;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x1022)) as u64;
                n.r[1] = 0xFDu64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E7F0; return;
                } else {
                    cur_pc = 0x8024E7D0;
                }
            }
            0x8024E7D0 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4A84)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E7F0; return;
                } else {
                    cur_pc = 0x8024E7E0;
                }
            }
            0x8024E7E0 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F4C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E7F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e7f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E7F0 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[10] as u32).wrapping_add(0x1023)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x153)) as u64;
                let b_taken = n.r[9] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F4C8; return;
                } else {
                    cur_pc = 0x8024E81C;
                }
            }
            0x8024E81C => {
                cyc += 20;
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0x1004)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x13C), n.r[15] as u16);
                n.r[14] = n.r32((n.r[10] as u32).wrapping_add(0x1008)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4456)) as u64;
                n.r[11] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x13A), n.r[11] as u16);
                n.r[8] = n.r32((n.r[10] as u32).wrapping_add(0x100C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[24] as u16);
                n.r[25] = n.r16((n.r[10] as u32).wrapping_add(0x1018)) as i16 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x136), n.r[25] as u16);
                n.r[9] = n.r16((n.r[10] as u32).wrapping_add(0x101A)) as i16 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x134), n.r[9] as u16);
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x1022)) as u64;
                n.r[16] = n.r[12] ^ n.r[13];
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8024E880;
                } else {
                    cur_pc = 0x8024E86C;
                }
            }
            0x8024E86C => {
                cyc += 6;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x2BF3)) as u64;
                n.r[15] = n.r[16] ^ 0x65u64;
                n.r[15] = if n.r[15] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[15];
                cur_pc = 0x8024E880;
            }
            0x8024E880 => {
                cyc += 4;
                n.w8((n.r[29] as u32).wrapping_add(0xAB), n.r[16] as u8);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xAB)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E8E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E890; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e890(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E890 => {
                cyc += 22;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x4440)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7848));
                n.fpu_mtc1(4, n.r[11] as u32);
                n.r[1] = 0x40B00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(18, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(2, 16, 8, 10);
                n.fpu_mtc1(8, 0u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(3, 4, 16, 18);
                n.fpu_d(32, 6, 4, 0);
                n.r[5] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF8024E8E8u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e8e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E8E8 => {
                cyc += 29;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x101E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7840));
                n.r[12] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[12] as u32);
                n.r[1] = 0x40B00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_w(32, 16, 10);
                n.fpu_mtc1(8, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(2, 6, 18, 4);
                n.fpu_mtc1(18, 0u32);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(3, 10, 6, 8);
                n.fpu_d(32, 16, 10, 0);
                n.r[5] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF8024E95Cu64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8024E95C => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0xAB)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E97C; return;
                } else {
                    cur_pc = 0x8024E968;
                }
            }
            0x8024E968 => {
                cyc += 5;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[5] = n.r[15];
                n.r[6] = n.r[15];
                n.r[31] = 0xFFFFFFFF8024E97Cu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024e97c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024E97C => {
                cyc += 28;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[8] as u32).wrapping_add(0x101C)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7838));
                n.fpu_mtc1(4, n.r[25] as u32);
                n.r[1] = 0x40B00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(18, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(2, 16, 8, 10);
                n.fpu_mtc1(8, 0u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(3, 4, 16, 18);
                n.fpu_d(32, 6, 4, 0);
                n.r[5] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF8024E9ECu64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8024E9EC => {
                cyc += 5;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[6] = n.r[9];
                n.r[31] = 0xFFFFFFFF8024EA00u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ea00(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EA00 => {
                cyc += 29;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[15] as u32).wrapping_add(0x1020)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7830));
                n.fpu_mtc1(10, n.r[11] as u32);
                n.r[1] = 0x40B00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_w(32, 16, 10);
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0x3F800000u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(2, 6, 18, 4);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(3, 10, 6, 8);
                n.fpu_d(32, 16, 10, 0);
                n.r[5] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF8024EA74u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8024EA74 => {
                cyc += 5;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[5] = n.r[14];
                n.r[6] = n.r[14];
                n.r[31] = 0xFFFFFFFF8024EA88u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ea88(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EA88 => {
                cyc += 28;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x101E)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x7828));
                n.fpu_mtc1(4, n.r[12] as u32);
                n.r[1] = 0x40B00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(18, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(2, 16, 8, 10);
                n.fpu_mtc1(8, 0u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(3, 4, 16, 18);
                n.fpu_d(32, 6, 4, 0);
                n.r[5] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF8024EAF8u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8024EAF8 => {
                cyc += 5;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[4] = n.r[10];
                n.r[6] = n.r[10];
                n.r[31] = 0xFFFFFFFF8024EB0Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024eb0c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EB0C => {
                cyc += 15;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x13C)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x13A)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as i16 as i64 as u64;
                n.fpu_mtc1(10, n.r[13] as u32);
                n.fpu_mtc1(16, n.r[15] as u32);
                n.fpu_mtc1(18, n.r[11] as u32);
                n.fpu_w(32, 10, 10);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 16);
                n.r[5] = n.fpu_mfc1(10);
                n.fpu_w(32, 18, 18);
                n.r[6] = n.fpu_mfc1(16);
                n.r[7] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF8024EB48u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x8024EB48 => {
                cyc += 5;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[4] = n.r[14];
                n.r[6] = n.r[14];
                n.r[31] = 0xFFFFFFFF8024EB5Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x8024EB5C => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024EB78u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x2C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x8024EB78 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0xAB)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024ECC8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024EB84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024eb84(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EB84 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFD700000u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[10] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFA940)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF5700000u64;
                n.r[10] = 0x7080000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x200u64;
                n.r[14] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF3000000u64;
                n.r[13] = 0x71F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8024EC04; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ec04(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EC04 => {
                cyc += 33;
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0xF200u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5680000u64;
                n.r[10] = n.r[10] | 0x800u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[15] = 0x80000u64;
                n.r[15] = n.r[15] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8024EC84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ec84(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EC84 => {
                cyc += 17;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = 0x70000u64;
                n.r[9] = n.r[9] | 0xC07Cu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[10] = 0x20u64;
                n.r[13] = 0x20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0xAC), n.r[13] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0xAE), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024EE20; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024ECC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ecc8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024ECC8 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFD700000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r[12] & n.r[1];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF5700000u64;
                n.r[25] = 0x7080000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x200u64;
                n.r[10] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024ED48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ed48(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024ED48 => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFFF3000000u64;
                n.r[8] = 0x77F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0xF100u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5680000u64;
                n.r[25] = n.r[25] | 0x1000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[9] = 0x80000u64;
                n.r[9] = n.r[9] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[10] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x8024EDC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024edc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EDC8 => {
                cyc += 23;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = 0xF0000u64;
                n.r[14] = n.r[14] | 0xC0FCu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[25] = 0x40u64;
                n.r[8] = 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[13] as u32);
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0xAC), n.r[8] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0xAE), n.r[25] as u16);
                cur_pc = 0x8024EE20;
            }
            0x8024EE20 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x15C0), n.r[12] as u16);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024EE48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ee48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EE48 => {
                cyc += 23;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x15C2), 0u64 as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as i16 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[12] as u32).wrapping_add(0x15C4), n.r[9] as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x15C6), 0u64 as u16);
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0xAE)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x8024EEA0;
            }
            0x8024EEA0 => {
                cyc += 11;
                n.r[12] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x15C8), n.r[13] as u16);
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0xAC)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024EEC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024eec8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EEC8 => {
                cyc += 23;
                n.r[25] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x15CA), n.r[25] as u16);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = 0xAu64;
                n.r[11] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x15CC), n.r[12] as u8);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = 0xAu64;
                n.r[25] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x15CD), n.r[10] as u8);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = 0xAu64;
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                cur_pc = 0x8024EF20;
            }
            0x8024EF20 => {
                cyc += 11;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x15CE), n.r[24] as u8);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = 0x8Cu64;
                n.r[10] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x15CF), n.r[9] as u8);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8024EF48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ef48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EF48 => {
                cyc += 23;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as i16 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x506C), n.r[13] as u32);
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x15C0), n.r[12] as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x15C2), 0u64 as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as i16 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x8024EFA0;
            }
            0x8024EFA0 => {
                cyc += 11;
                n.w16((n.r[12] as u32).wrapping_add(0x15C4), n.r[11] as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x15C6), 0u64 as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8024EFC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024efc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024EFC8 => {
                cyc += 23;
                n.r[13] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x15C8), 0u64 as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0xAC)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x15CA), n.r[10] as u16);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = 0xAu64;
                n.r[11] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x15CC), n.r[15] as u8);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[8] = 0xAu64;
                cur_pc = 0x8024F020;
            }
            0x8024F020 => {
                cyc += 11;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x15CD), n.r[8] as u8);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[14] = 0xAu64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x15CE), n.r[14] as u8);
                n.cycles = cyc; n.pc = 0x8024F048; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f048(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F048 => {
                cyc += 23;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = 0x8Cu64;
                n.r[8] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x15CF), n.r[9] as u8);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as i16 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x506C), n.r[13] as u32);
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[10] as u32).wrapping_add(0x15C0), n.r[15] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8024F0A0;
            }
            0x8024F0A0 => {
                cyc += 11;
                n.w16((n.r[24] as u32).wrapping_add(0x15C2), 0u64 as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as i16 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x15C4), n.r[13] as u16);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024F0C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f0c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F0C8 => {
                cyc += 23;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x15C6), 0u64 as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x15C8), 0u64 as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x15CA), 0u64 as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = 0xAu64;
                n.r[11] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8024F120;
            }
            0x8024F120 => {
                cyc += 11;
                n.w8((n.r[14] as u32).wrapping_add(0x15CC), n.r[9] as u8);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = 0xAu64;
                n.r[25] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x15CD), n.r[15] as u8);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024F148; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f148(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F148 => {
                cyc += 23;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = 0xAu64;
                n.r[9] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x15CE), n.r[12] as u8);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[13] = 0x8Cu64;
                n.r[15] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x15CF), n.r[13] as u8);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as i16 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x506C), n.r[24] as u32);
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x15C0), n.r[12] as u16);
                cur_pc = 0x8024F1A0;
            }
            0x8024F1A0 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x15C2), 0u64 as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024F1C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f1c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F1C8 => {
                cyc += 23;
                n.r[12] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x15C4), n.r[24] as u16);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x15C6), 0u64 as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0xAE)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x15C8), n.r[14] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                cur_pc = 0x8024F220;
            }
            0x8024F220 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x15CA), 0u64 as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[25] = 0xAu64;
                n.r[10] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x15CC), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x8024F248; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f248(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F248 => {
                cyc += 23;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = 0xAu64;
                n.r[11] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x15CD), n.r[15] as u8);
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = 0xAu64;
                n.r[25] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x15CE), n.r[12] as u8);
                n.r[13] = 0x8Cu64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x15CF), n.r[13] as u8);
                cur_pc = 0x8024F2A0;
            }
            0x8024F2A0 => {
                cyc += 7;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D6)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x506C), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F334; return;
                } else {
                    cur_pc = 0x8024F2BC;
                }
            }
            0x8024F2BC => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[14] = n.r[12] & 0x81u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F334; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024F2D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f2d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F2D0 => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0x1022)) as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F334; return;
                } else {
                    cur_pc = 0x8024F300;
                }
            }
            0x8024F300 => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[12] = 0x1040000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[25] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x1540)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8024F334; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f334(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F334 => {
                cyc += 20;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[10] = 0x1040000u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[9] as u32);
                n.w32(n.r[24] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[12] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x2C0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[10] = 0x4300000u64;
                n.r[10] = n.r[10] | 0x40u64;
                cur_pc = 0x8024F380;
            }
            0x8024F380 => {
                cyc += 14;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[9] as u32);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[24] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x506C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[12] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1580)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024F3B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f3b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F3B4 => {
                cyc += 20;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.r[25] = 0xA14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[9] as u32);
                n.w32(n.r[24] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.r[13] = 0x141Eu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[8] as u32);
                cur_pc = 0x8024F400;
            }
            0x8024F400 => {
                cyc += 14;
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[24] as u32);
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43D6)) as u64;
                cur_pc = 0x8024F434;
            }
            0x8024F434 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F4A4; return;
                } else {
                    cur_pc = 0x8024F43C;
                }
            }
            0x8024F43C => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[15] = n.r[11] & 0x81u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024F4A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024F450; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f450(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F450 => {
                cyc += 12;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x1022)) as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[25] != n.r[12];
                if b_taken {
                    cur_pc = 0x8024F4A4;
                } else {
                    cur_pc = 0x8024F480;
                }
            }
            0x8024F480 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x8024F4A4;
            }
            0x8024F4A4 => {
                cyc += 10;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[10] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x8024F4C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f4c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F4C8 => {
                cyc += 14;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43CC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E72C; return;
                } else {
                    cur_pc = 0x8024F500;
                }
            }
            0x8024F500 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f520(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F520 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[15] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x1301u64;
                n.r[13] = 0x80000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.r[15] = n.r[15] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024F5A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f5a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F5A0 => {
                cyc += 33;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = 0x100000u64;
                n.r[10] = n.r[10] | 0x2204u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBB000000u64;
                n.r[14] = n.r[14] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFC120000u64;
                n.r[10] = n.r[10] | 0x1824u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024F620; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f620(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F620 => {
                cyc += 33;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFF330000u64;
                n.r[12] = n.r[12] | 0xFFFFu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBA000000u64;
                n.r[25] = n.r[25] | 0xC02u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = 0x2000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB9000000u64;
                n.r[12] = n.r[12] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = 0x500000u64;
                n.r[14] = n.r[14] | 0x4340u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                cur_pc = 0x8024F6A0;
            }
            0x8024F6A0 => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x87), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x88), 0u32);
                n.cycles = cyc; n.pc = 0x8024F6C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f6c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F6C0 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x1022)) as u64;
                n.r[1] = 0xFEu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024F6F8;
                } else {
                    cur_pc = 0x8024F6EC;
                }
            }
            0x8024F6EC => {
                cyc += 3;
                n.r[11] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x87), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x8024F704;
                } else {
                    cur_pc = 0x8024F6F8;
                }
            }
            0x8024F6F8 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[13] as u32);
                cur_pc = 0x8024F704;
            }
            0x8024F704 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x87)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8024F6C0; return; }
                    cur_pc = 0x8024F6C0;
                } else {
                    n.cycles = cyc; n.pc = 0x8024F710; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f710(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F710 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFD700000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & n.r[1];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5700000u64;
                n.r[10] = 0x7080000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x200u64;
                n.r[13] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024F790; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f790(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F790 => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFFF3000000u64;
                n.r[9] = 0x77F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0xF100u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[25] as u32);
                n.w32(n.r[10] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5680000u64;
                n.r[10] = n.r[10] | 0x1000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = 0x80000u64;
                n.r[11] = n.r[11] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x8024F810; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f810(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F810 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = 0xF0000u64;
                n.r[25] = n.r[25] | 0xC0FCu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[14] as u32);
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43C8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x1004)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x84), n.r[14] as u16);
                n.r[24] = n.r32((n.r[12] as u32).wrapping_add(0x1008)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x82), n.r[15] as u16);
                n.cycles = cyc; n.pc = 0x8024F890; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f890(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F890 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[12] as u32).wrapping_add(0x100C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x80), n.r[8] as u16);
                n.r[9] = n.r16((n.r[12] as u32).wrapping_add(0x1018)) as i16 as i64 as u64;
                n.r[8] = 0x7E0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[10] = n.r16((n.r[12] as u32).wrapping_add(0x101A)) as i16 as i64 as u64;
                n.r[11] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x7C), n.r[10] as u16);
                n.w16((n.r[13] as u32).wrapping_add(0x18C0), n.r[11] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = 0x7E0u64;
                n.r[11] = 0xAu64;
                n.w16((n.r[14] as u32).wrapping_add(0x18C2), 0u64 as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x7C)) as i16 as i64 as u64;
                n.r[14] = 0xAu64;
                n.w16((n.r[15] as u32).wrapping_add(0x18C4), n.r[24] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[15] = 0xAu64;
                n.w16((n.r[25] as u32).wrapping_add(0x18C6), 0u64 as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x18C8), n.r[8] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[8] = 0x8Cu64;
                n.w16((n.r[9] as u32).wrapping_add(0x18CA), n.r[10] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x18CC), n.r[11] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x18CD), n.r[14] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x18CE), n.r[15] as u8);
                n.cycles = cyc; n.pc = 0x8024F910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f910(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F910 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = 0x7E0u64;
                n.w8((n.r[12] as u32).wrapping_add(0x18CF), n.r[8] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x7E)) as i16 as i64 as u64;
                n.r[12] = 0xAu64;
                n.w16((n.r[9] as u32).wrapping_add(0x18D0), n.r[10] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = 0xAu64;
                n.w16((n.r[11] as u32).wrapping_add(0x18D2), 0u64 as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x7C)) as i16 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x18D4), n.r[13] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = 0xAu64;
                n.w16((n.r[24] as u32).wrapping_add(0x18D6), 0u64 as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[24] = 0x8Cu64;
                n.w16((n.r[15] as u32).wrapping_add(0x18D8), 0u64 as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x18DA), n.r[25] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x18DC), n.r[12] as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x18DD), n.r[9] as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x18DE), n.r[13] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x18DF), n.r[24] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x7E)) as i16 as i64 as u64;
                n.r[15] = 0xAu64;
                n.cycles = cyc; n.pc = 0x8024F990; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024f990(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024F990 => {
                cyc += 33;
                n.w16((n.r[8] as u32).wrapping_add(0x18E0), n.r[25] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[8] = 0xAu64;
                n.w16((n.r[12] as u32).wrapping_add(0x18E2), 0u64 as u16);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x7C)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x18E4), n.r[9] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = 0xAu64;
                n.r[11] = 0x8Cu64;
                n.w16((n.r[13] as u32).wrapping_add(0x18E6), 0u64 as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x18E8), 0u64 as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x18EA), 0u64 as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x18EC), n.r[15] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x18ED), n.r[8] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x18EE), n.r[10] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x18EF), n.r[11] as u8);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x7E)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[11] = 0x7E0u64;
                n.r[24] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x18F0), n.r[24] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[24] = 0xAu64;
                n.w16((n.r[25] as u32).wrapping_add(0x18F2), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x8024FA10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024fa10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FA10 => {
                cyc += 33;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x7C)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = 0xAu64;
                n.r[12] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x18F4), n.r[12] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[12] = 0xAu64;
                n.w16((n.r[9] as u32).wrapping_add(0x18F6), 0u64 as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = 0x8Cu64;
                n.w16((n.r[13] as u32).wrapping_add(0x18F8), n.r[11] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x18FA), 0u64 as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x18FC), n.r[24] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x18FD), n.r[25] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x18FE), n.r[12] as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x18FF), n.r[9] as u8);
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x80)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x82)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x84)) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[24] as u32);
                n.fpu_mtc1(6, n.r[14] as u32);
                n.fpu_mtc1(4, n.r[13] as u32);
                n.fpu_w(32, 8, 8);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x240)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 6);
                n.r[7] = n.fpu_mfc1(8);
                cur_pc = 0x8024FA90;
            }
            0x8024FA90 => {
                cyc += 5;
                n.fpu_w(32, 4, 4);
                n.r[6] = n.fpu_mfc1(6);
                n.r[5] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF8024FAA4u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024faa4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FAA4 => {
                cyc += 23;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0xCDA)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x7820));
                n.fpu_mtc1(10, n.r[15] as u32);
                n.r[1] = 0x40B00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_w(32, 16, 10);
                n.fpu_mtc1(8, 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x280)) as i32 as i64 as u64;
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(2, 6, 18, 4);
                n.fpu_mtc1(18, 0u32);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(3, 10, 6, 8);
                n.fpu_d(32, 16, 10, 0);
                n.r[5] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF8024FB00u64;
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024fb00(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FB00 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = 0x1040000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = 0x2000000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x240)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[15] = 0x1000000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x280)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[13] = 0x4300000u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024FB80; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024fb80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FB80 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = 0x2000000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x18C0)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.r[11] = 0xA14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[12] as u32);
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBF000000u64;
                n.r[8] = 0x141Eu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x8024FC00;
            }
            0x8024FC00 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[9] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024fc2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FC2C => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x49E8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[24] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[24];
                let b_taken = n.r[16] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8024FCA8;
                } else {
                    cur_pc = 0x8024FC60;
                }
            }
            0x8024FC60 => {
                cyc += 6;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x49EC)) as u64;
                n.r[25] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[25];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8024FCA8;
                } else {
                    cur_pc = 0x8024FC78;
                }
            }
            0x8024FC78 => {
                cyc += 13;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0u64;
                n.r[16] = 0x0u64;
                n.r[1] = 0x0u64;
                n.r[11] = n.r[9] & 0x1801u64;
                n.r[16] = n.r[16] ^ n.r[11];
                n.r[1] = n.r[1] ^ n.r[10];
                n.r[16] = n.r[16] | n.r[1];
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[16] = if 0u64 < n.r[16] { 1 } else { 0 };
                cur_pc = 0x8024FCA8;
            }
            0x8024FCA8 => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5D), n.r[16] as u8);
                let b_taken = n.r[12] == n.r[13];
                n.w32((n.r[29] as u32).wrapping_add(0x60), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802502CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024FCC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024fcc4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FCC4 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x8024FCFC;
                } else {
                    cur_pc = 0x8024FCF0;
                }
            }
            0x8024FCF0 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x5D)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025028C; return;
                } else {
                    cur_pc = 0x8024FCFC;
                }
            }
            0x8024FCFC => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFFu64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024FD3C;
                } else {
                    cur_pc = 0x8024FD2C;
                }
            }
            0x8024FD2C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x901)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025028C; return;
                } else {
                    cur_pc = 0x8024FD3C;
                }
            }
            0x8024FD3C => {
                cyc += 12;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFDu64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024FD8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024FD6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024fd6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FD6C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4A84)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8024FD8C;
                } else {
                    cur_pc = 0x8024FD7C;
                }
            }
            0x8024FD7C => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025028C; return;
                } else {
                    cur_pc = 0x8024FD8C;
                }
            }
            0x8024FD8C => {
                cyc += 18;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBC000000u64;
                n.r[9] = n.r[9] | 0x1806u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024FDD4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8024FDD4 => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & 0x1801u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024FE00; return;
                } else {
                    cur_pc = 0x8024FDF8;
                }
            }
            0x8024FDF8 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024FE48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024FE00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024fe00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FE00 => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFEu64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    cur_pc = 0x8024FE38;
                } else {
                    cur_pc = 0x8024FE30;
                }
            }
            0x8024FE30 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8024FE48;
                } else {
                    cur_pc = 0x8024FE38;
                }
            }
            0x8024FE38 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5E), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x8024FE54;
                } else {
                    cur_pc = 0x8024FE48;
                }
            }
            0x8024FE48 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x56F5)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5E), n.r[12] as u8);
                cur_pc = 0x8024FE54;
            }
            0x8024FE54 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x5E)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024FEB4; return;
                } else {
                    cur_pc = 0x8024FE60;
                }
            }
            0x8024FE60 => {
                cyc += 18;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x1C06u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024FEA8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4464)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024fea8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FEA8 => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024FF04; return;
                } else {
                    cur_pc = 0x8024FEB4;
                }
            }
            0x8024FEB4 => {
                cyc += 18;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBC000000u64;
                n.r[13] = n.r[13] | 0x1C06u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024FEFCu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4468)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8024FEFC => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x8024FF04; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ff04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FF04 => {
                cyc += 31;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.r[15] = 0xFFFFFFFFFB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB6000000u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x44C0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r[9] & 0xFFu64;
                cur_pc = 0x8024FF7C;
            }
            0x8024FF7C => {
                cyc += 3;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024FF84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ff84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024FF84 => {
                cyc += 10;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250028; return;
                } else {
                    cur_pc = 0x8024FFAC;
                }
            }
            0x8024FFAC => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x81u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250028; return;
                } else {
                    cur_pc = 0x8024FFC0;
                }
            }
            0x8024FFC0 => {
                cyc += 13;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[13] != n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80250028; return;
                } else {
                    cur_pc = 0x8024FFF4;
                }
            }
            0x8024FFF4 => {
                cyc += 14;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = 0x1020000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = 0x2000000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1500)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80250028; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

