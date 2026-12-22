// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802E0FF0 {
            if v_pc < 0x802E07FC {
                if v_pc < 0x802E03B0 {
                    if v_pc < 0x802E01DC {
                        if v_pc >= 0x802E0020 && v_pc <= 0x802E00A8 { f_802e0020(n); }
                        else                         if v_pc >= 0x802E00C8 && v_pc <= 0x802E011C { f_802e00c8(n); }
                        else                         if v_pc >= 0x802E0138 && v_pc <= 0x802E01B8 { f_802e0138(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E01DC && v_pc <= 0x802E022C { f_802e01dc(n); }
                        else                         if v_pc >= 0x802E027C && v_pc <= 0x802E02F0 { f_802e027c(n); }
                        else                         if v_pc >= 0x802E0310 && v_pc <= 0x802E0368 { f_802e0310(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802E05A0 {
                        if v_pc >= 0x802E03B0 && v_pc <= 0x802E0450 { f_802e03b0(n); }
                        else                         if v_pc >= 0x802E045C && v_pc <= 0x802E0480 { f_802e045c(n); }
                        else                         if v_pc >= 0x802E04F8 && v_pc <= 0x802E056C { f_802e04f8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E05A0 && v_pc <= 0x802E0628 { f_802e05a0(n); }
                        else                         if v_pc >= 0x802E0630 && v_pc <= 0x802E06B8 { f_802e0630(n); }
                        else                         if v_pc >= 0x802E06D0 && v_pc <= 0x802E075C { f_802e06d0(n); }
                        else                         if v_pc >= 0x802E0764 && v_pc <= 0x802E07E0 { f_802e0764(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802E0BD8 {
                    if v_pc < 0x802E09AC {
                        if v_pc >= 0x802E07FC && v_pc <= 0x802E0890 { f_802e07fc(n); }
                        else                         if v_pc >= 0x802E08A0 && v_pc <= 0x802E0914 { f_802e08a0(n); }
                        else                         if v_pc >= 0x802E0918 && v_pc <= 0x802E09A0 { f_802e0918(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E09AC && v_pc <= 0x802E0A20 { f_802e09ac(n); }
                        else                         if v_pc >= 0x802E0A3C && v_pc <= 0x802E0AD4 { f_802e0a3c(n); }
                        else                         if v_pc >= 0x802E0AD8 && v_pc <= 0x802E0B44 { f_802e0ad8(n); }
                        else                         if v_pc >= 0x802E0B58 && v_pc <= 0x802E0BB8 { f_802e0b58(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802E0DA0 {
                        if v_pc >= 0x802E0BD8 && v_pc <= 0x802E0C38 { f_802e0bd8(n); }
                        else                         if v_pc >= 0x802E0C4C && v_pc <= 0x802E0C9C { f_802e0c4c(n); }
                        else                         if v_pc >= 0x802E0CFC && v_pc <= 0x802E0D84 { f_802e0cfc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E0DA0 && v_pc <= 0x802E0E34 { f_802e0da0(n); }
                        else                         if v_pc >= 0x802E0E38 && v_pc <= 0x802E0E84 { f_802e0e38(n); }
                        else                         if v_pc >= 0x802E0EC4 && v_pc <= 0x802E0F1C { f_802e0ec4(n); }
                        else                         if v_pc >= 0x802E0F4C && v_pc <= 0x802E0FB8 { f_802e0f4c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802E1778 {
                if v_pc < 0x802E13D0 {
                    if v_pc < 0x802E11C8 {
                        if v_pc >= 0x802E0FF0 && v_pc <= 0x802E1088 { f_802e0ff0(n); }
                        else                         if v_pc >= 0x802E108C && v_pc <= 0x802E1120 { f_802e108c(n); }
                        else                         if v_pc >= 0x802E1128 && v_pc <= 0x802E11BC { f_802e1128(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E11C8 && v_pc <= 0x802E1218 { f_802e11c8(n); }
                        else                         if v_pc >= 0x802E1234 && v_pc <= 0x802E129C { f_802e1234(n); }
                        else                         if v_pc >= 0x802E12AC && v_pc <= 0x802E132C { f_802e12ac(n); }
                        else                         if v_pc >= 0x802E1334 && v_pc <= 0x802E13BC { f_802e1334(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802E1550 {
                        if v_pc >= 0x802E13D0 && v_pc <= 0x802E1458 { f_802e13d0(n); }
                        else                         if v_pc >= 0x802E1460 && v_pc <= 0x802E14E0 { f_802e1460(n); }
                        else                         if v_pc >= 0x802E14EC && v_pc <= 0x802E1548 { f_802e14ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E1550 && v_pc <= 0x802E15B0 { f_802e1550(n); }
                        else                         if v_pc >= 0x802E15B8 && v_pc <= 0x802E1614 { f_802e15b8(n); }
                        else                         if v_pc >= 0x802E1618 && v_pc <= 0x802E16BC { f_802e1618(n); }
                        else                         if v_pc >= 0x802E16C4 && v_pc <= 0x802E16FC { f_802e16c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802E1BC0 {
                    if v_pc < 0x802E1934 {
                        if v_pc >= 0x802E1778 && v_pc <= 0x802E17C8 { f_802e1778(n); }
                        else                         if v_pc >= 0x802E1820 && v_pc <= 0x802E1820 { f_802e1820(n); }
                        else                         if v_pc >= 0x802E18A0 && v_pc <= 0x802E1924 { f_802e18a0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E1934 && v_pc <= 0x802E19B8 { f_802e1934(n); }
                        else                         if v_pc >= 0x802E19D4 && v_pc <= 0x802E1A74 { f_802e19d4(n); }
                        else                         if v_pc >= 0x802E1A88 && v_pc <= 0x802E1B28 { f_802e1a88(n); }
                        else                         if v_pc >= 0x802E1B2C && v_pc <= 0x802E1BA4 { f_802e1b2c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802E1D88 {
                        if v_pc >= 0x802E1BC0 && v_pc <= 0x802E1C40 { f_802e1bc0(n); }
                        else                         if v_pc >= 0x802E1C74 && v_pc <= 0x802E1CF0 { f_802e1c74(n); }
                        else                         if v_pc >= 0x802E1CFC && v_pc <= 0x802E1D80 { f_802e1cfc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E1D88 && v_pc <= 0x802E1E18 { f_802e1d88(n); }
                        else                         if v_pc >= 0x802E1E1C && v_pc <= 0x802E1EA8 { f_802e1e1c(n); }
                        else                         if v_pc >= 0x802E1EC4 && v_pc <= 0x802E1F4C { f_802e1ec4(n); }
                        else                         if v_pc >= 0x802E1F60 && v_pc <= 0x802E1FF8 { f_802e1f60(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802E0020 || nxt > 0x802E1FF8 { return; }
    }
}

pub fn f_802e0020(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0020 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[1] as u32).wrapping_sub(0x1EA0)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E0034 => {
                cyc += 3;
                n.r[19] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x7890)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0078;
                } else {
                    cur_pc = 0x802E0040;
                }
            }
            0x802E0040 => {
                cyc += 3;
                n.r[19] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x78F8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0078;
                } else {
                    cur_pc = 0x802E004C;
                }
            }
            0x802E004C => {
                cyc += 3;
                n.r[19] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x7980)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0078;
                } else {
                    cur_pc = 0x802E0058;
                }
            }
            0x802E0058 => {
                cyc += 3;
                n.r[19] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x79A8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0078;
                } else {
                    cur_pc = 0x802E0064;
                }
            }
            0x802E0064 => {
                cyc += 3;
                n.r[19] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x79D0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0078;
                } else {
                    cur_pc = 0x802E0070;
                }
            }
            0x802E0070 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[19] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0078;
                } else {
                    cur_pc = 0x802E0078;
                }
            }
            0x802E0078 => {
                cyc += 12;
                n.r[8] = n.r32(n.r[19] as u32) as i32 as i64 as u64;
                n.r[10] = 0x28u64;
                n.r[17] = 0x2u64;
                n.w8((n.r[21] as u32).wrapping_add(0x24), n.r[8] as u8);
                n.r[9] = n.r32((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.w32((n.r[21] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[6] = n.r[22];
                n.r[31] = 0xFFFFFFFF802E00A8u64;
                n.r[7] = n.r[8] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802E00A8 => {
                cyc += 8;
                n.w32((n.r[21] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[7] = n.r32((n.r[21] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802E00C8u64;
                n.r[6] = n.r[22];
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e00c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E00C8 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[21] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[21] as u32).wrapping_add(0x14), n.r[2] as u32);
                n.w32((n.r[21] as u32).wrapping_add(0x18), n.r[2] as u32);
                let b_taken = n.r[12] == 0u64;
                n.r[3] = 0u64;
                if b_taken {
                    cur_pc = 0x802E0108;
                } else {
                    cur_pc = 0x802E00DC;
                }
            }
            0x802E00DC => {
                cyc += 2;
                n.r[13] = n.r32((n.r[21] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802E00E0;
            }
            0x802E00E0 => {
                cyc += 10;
                n.r[14] = ((n.r[3] as u32) << 1) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16(n.r[15] as u32, 0u64 as u16);
                n.r[25] = n.r32((n.r[21] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r[3] & 0xFFFFu64;
                n.r[3] = n.r[24];
                n.r[1] = if n.r[24] < n.r[25] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[13] = n.r32((n.r[21] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E00E0; return; }
                    cur_pc = 0x802E00E0;
                } else {
                    cur_pc = 0x802E0108;
                }
            }
            0x802E0108 => {
                cyc += 5;
                n.r[8] = n.r8((n.r[21] as u32).wrapping_add(0x24)) as u64;
                n.r[20] = 0u64;
                n.r[1] = 0x3F800000u64;
                let b_taken = (n.r[8] as i64) <= 0;
                n.r[30] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0368; return;
                } else {
                    cur_pc = 0x802E011C;
                }
            }
            0x802E011C => {
                cyc += 8;
                n.fpu_mtc1(24, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(22, (n.r[1] as u32).wrapping_sub(0x1E88));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_mtc1(26, 0u32);
                n.fpu_ldc1(20, (n.r[1] as u32).wrapping_sub(0x1E80));
                n.r[23] = 0x28u64;
                n.cycles = cyc; n.pc = 0x802E0138; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0138(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0138 => {
                cyc += 26;
                n.multu(n.r[20] as u32, n.r[23] as u32);
                n.r[11] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[21] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = ((n.r[19] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = n.r[17] & 0xFFFFu64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[19] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[17] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = n.lo;
                n.r[16] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32(n.r[16] as u32, n.r[13] as u32);
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[8] = n.r[17] & 0xFFFFu64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[19] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = n.r[17] & 0xFFFFu64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[19] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0xA), n.r[11] as u16);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                cur_pc = 0x802E019C;
            }
            0x802E019C => {
                cyc += 8;
                n.r[17] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = n.r[17] & 0xFFFFu64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[19] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x8), n.r[15] as u16);
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802E01B8;
            }
            0x802E01B8 => {
                cyc += 9;
                n.r[10] = n.r[17] & 0xFFFFu64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[19] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0xC), n.r[9] as u16);
                n.r[2] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[17] = n.r[10];
                n.r[24] = n.r[17];
                let b_taken = n.r[2] == 0u64;
                n.r[17] = ((n.r[24] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E02B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E01DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e01dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E01DC => {
                cyc += 16;
                n.fpu_mtc1(4, n.r[2] as u32);
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.r[17] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = n.r[17] & 0xFFFFu64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[24] as u32);
                n.r[17] = n.r[13];
                n.fpu_s(3, 8, 6, 22);
                n.r[25] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[19] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x41F00000u64;
                n.fpu_w(33, 16, 10);
                let b_taken = (n.r[24] as i64) >= 0;
                n.fpu_swc1(8, (n.r[16] as u32).wrapping_add(0x10));
                if b_taken {
                    cur_pc = 0x802E022C;
                } else {
                    cur_pc = 0x802E021C;
                }
            }
            0x802E021C => {
                cyc += 5;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(0, 16, 16, 18);
                cur_pc = 0x802E022C;
            }
            0x802E022C => {
                cyc += 20;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = n.r[17] & 0xFFFFu64;
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_swc1(24, (n.r[16] as u32).wrapping_add(0x14));
                n.w32((n.r[16] as u32).wrapping_add(0x18), 0u32);
                n.fpu_w(32, 6, 4);
                n.r[11] = 0x34u64;
                n.r[17] = n.r[10];
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[6] = n.r[22];
                n.fpu_s(33, 8, 6, 0);
                n.r[7] = n.r[30];
                n.fpu_d(3, 10, 8, 20);
                n.fpu_d(2, 18, 10, 16);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_swc1(4, (n.r[16] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF802E027Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e027c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E027C => {
                cyc += 8;
                n.w32((n.r[16] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.r[12] = 0x20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[6] = n.r[22];
                n.r[31] = 0xFFFFFFFF802E029Cu64;
                n.r[7] = n.r[30];
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802E029C => {
                cyc += 7;
                n.r[13] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x14), n.r[2] as u32);
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_swc1(26, (n.r[14] as u32).wrapping_add(0x20));
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x24), n.r[30] as u32);
                if b_taken {
                    cur_pc = 0x802E02C4;
                } else {
                    cur_pc = 0x802E02B8;
                }
            }
            0x802E02B8 => {
                cyc += 4;
                n.r[25] = n.r[17] & 0xFFFFu64;
                n.w32((n.r[16] as u32).wrapping_add(0x24), 0u32);
                n.r[17] = n.r[25];
                cur_pc = 0x802E02C4;
            }
            0x802E02C4 => {
                cyc += 7;
                n.r[8] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[18] = ((n.r[19] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                let b_taken = n.r[9] == 0u64;
                n.r[6] = n.r[22];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0340; return;
                } else {
                    cur_pc = 0x802E02E0;
                }
            }
            0x802E02E0 => {
                cyc += 4;
                n.r[10] = 0x30u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF802E02F0u64;
                n.r[7] = n.r[30];
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802E02F0 => {
                cyc += 8;
                n.w32((n.r[16] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[11] = 0x8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[6] = n.r[22];
                n.r[31] = 0xFFFFFFFF802E0310u64;
                n.r[7] = n.r[30];
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0310(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0310 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = n.r[17] & 0xFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x28), n.r[2] as u32);
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = n.r[15];
                n.w16(n.r[14] as u32, n.r[13] as u16);
                n.r[31] = 0xFFFFFFFF802E0338u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DFEF0; return;
            }
            0x802E0338 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r8((n.r[21] as u32).wrapping_add(0x24)) as u64;
                if b_taken {
                    cur_pc = 0x802E0354;
                } else {
                    cur_pc = 0x802E0340;
                }
            }
            0x802E0340 => {
                cyc += 6;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = n.r[17] & 0xFFFFu64;
                n.w32((n.r[16] as u32).wrapping_add(0x20), 0u32);
                n.r[17] = n.r[24];
                n.r[8] = n.r8((n.r[21] as u32).wrapping_add(0x24)) as u64;
                cur_pc = 0x802E0354;
            }
            0x802E0354 => {
                cyc += 5;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = n.r[20] & 0xFFFFu64;
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[20] = n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0138; return;
                } else {
                    cur_pc = 0x802E0368;
                }
            }
            0x802E0368 => {
                cyc += 16;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_ldc1(26, (n.r[29] as u32).wrapping_add(0x38));
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e03b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E03B0 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as i32) >> 16) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.r[17] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[4] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r[4];
                n.r[17] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = n.r[6];
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E03FCu64;
                n.r[6] = n.r[7];
                n.cycles = cyc; n.pc = 0x802DFF90; return;
            }
            0x802E03FC => {
                cyc += 5;
                n.r[24] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[6] = ((n.r[24] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E0410u64;
                n.r[4] = ((n.r[6] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E4E90; return;
            }
            0x802E0410 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = 0x2u64;
                n.r[6] = ((n.r[25] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E0428u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E0450; return;
            }
            0x802E0428 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = ((n.r[10] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E0450 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[5] != n.r[1];
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0478; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E045C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e045c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E045C => {
                cyc += 8;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[2] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[6] as u32);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x14), n.r[8] as u32);
                cur_pc = 0x802E0478;
            }
            0x802E0478 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E0480 => {
                cyc += 30;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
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
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = 0x2000000u64;
                n.r[2] = ((n.r[6] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = 0x2000000u64;
                n.r[14] = n.r[14] | 0x440u64;
                n.r[15] = n.r[15] | 0x580u64;
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[2] as u32);
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[21] = n.r[6];
                n.r[23] = n.r[5];
                n.r[30] = n.r[7];
                n.r[20] = n.r[4];
                n.r[16] = 0u64;
                let b_taken = (n.r[24] as i64) <= 0;
                n.r[19] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E056C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E04F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e04f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E04F8 => {
                cyc += 5;
                n.r[18] = 0xC000000u64;
                n.r[18] = n.r[18] | 0x7FFFu64;
                n.r[17] = n.r[3];
                n.r[22] = n.r[2] & 0xFFFFu64;
                cur_pc = 0x802E0508;
            }
            0x802E0508 => {
                cyc += 8;
                n.r[4] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[19] as u32);
                n.r[5] = n.r[23];
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r[21];
                n.r[7] = n.r[30];
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E0528u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E0528 => {
                cyc += 17;
                n.r[10] = 0x6C00000u64;
                n.r[11] = 0x8000000u64;
                n.r[9] = 0x8000000u64;
                n.r[10] = n.r[10] | 0x440u64;
                n.r[11] = n.r[11] | 0x580u64;
                n.w32(n.r[2] as u32, n.r[9] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[22] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[18] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x10), n.r[18] as u32);
                n.r[12] = n.r32((n.r[20] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[19] = ((n.r[2] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E0508; return; }
                    cur_pc = 0x802E0508;
                } else {
                    cur_pc = 0x802E056C;
                }
            }
            0x802E056C => {
                cyc += 13;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[2] = n.r[19];
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e05a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E05A0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[5] == n.r[1];
                n.r[7] = n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0704; return;
                } else {
                    cur_pc = 0x802E05B4;
                }
            }
            0x802E05B4 => {
                cyc += 3;
                n.r[1] = 0x5u64;
                let b_taken = n.r[5] != n.r[1];
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E0768; return;
                } else {
                    cur_pc = 0x802E05C0;
                }
            }
            0x802E05C0 => {
                cyc += 8;
                n.w32((n.r[4] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.r[14] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x38), 0u32);
                n.r[15] = 0xFFFFFFFF802E0000u64;
                n.w32((n.r[4] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.r[2] = n.r8((n.r[6] as u32).wrapping_add(0x8)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[2] = n.r32((n.r[7] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                    cur_pc = 0x802E05F8;
                } else {
                    cur_pc = 0x802E05E0;
                }
            }
            0x802E05E0 => {
                cyc += 3;
                n.r[4] = 0x1u64;
                let b_taken = n.r[2] == n.r[4];
                n.r[8] = 0xFFFFFFFF802E0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E06B8; return;
                } else {
                    cur_pc = 0x802E05EC;
                }
            }
            0x802E05EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0768; return;
                } else {
                    cur_pc = 0x802E05F4;
                }
            }
            0x802E05F4 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[7] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                cur_pc = 0x802E05F8;
            }
            0x802E05F8 => {
                cyc += 8;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xC4C)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[24] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = 0x9u64;
                n.div(n.r[24] as i32, n.r[5] as i32);
                n.r[25] = n.lo;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802E061C;
                } else {
                    cur_pc = 0x802E0618;
                }
            }
            0x802E0618 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802E0618); return;
            }
            0x802E061C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[5] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0634; return;
                } else {
                    cur_pc = 0x802E0628;
                }
            }
            0x802E0628 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0634; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E0630; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0630(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0630 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802E0630); return;
            }
            0x802E0634 => {
                cyc += 14;
                n.multu(n.r[25] as u32, n.r[5] as u32);
                n.r[8] = n.lo;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[2] = n.r32((n.r[7] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.multu(n.r[10] as u32, n.r[11] as u32);
                n.r[12] = n.lo;
                n.w32((n.r[7] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.w32((n.r[7] as u32).wrapping_add(0x24), 0u32);
                    cur_pc = 0x802E06AC;
                } else {
                    cur_pc = 0x802E066C;
                }
            }
            0x802E066C => {
                cyc += 13;
                n.r[13] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[7] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[6] = 0x20u64;
                n.w32((n.r[7] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.r[14] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.r[24] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E06A0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDDE0; return;
            }
            0x802E06A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0768; return;
                } else {
                    cur_pc = 0x802E06A8;
                }
            }
            0x802E06A8 => {
                cyc += 2;
                n.w32((n.r[7] as u32).wrapping_add(0x24), 0u32);
                cur_pc = 0x802E06AC;
            }
            0x802E06AC => {
                cyc += 3;
                n.w32((n.r[7] as u32).wrapping_add(0x20), 0u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[7] as u32).wrapping_add(0x1C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0764; return;
                } else {
                    cur_pc = 0x802E06B8;
                }
            }
            0x802E06B8 => {
                cyc += 6;
                n.r[2] = n.r32((n.r[7] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x774)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.w32((n.r[7] as u32).wrapping_add(0x24), 0u32);
                    n.cycles = cyc; n.pc = 0x802E06F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E06D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e06d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E06D0 => {
                cyc += 9;
                n.r[9] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.r[10] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0x20), n.r[11] as u32);
                n.r[12] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[7] as u32).wrapping_add(0x24), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0764; return;
                } else {
                    cur_pc = 0x802E06F4;
                }
            }
            0x802E06F4 => {
                cyc += 2;
                n.w32((n.r[7] as u32).wrapping_add(0x24), 0u32);
                cur_pc = 0x802E06F8;
            }
            0x802E06F8 => {
                cyc += 3;
                n.w32((n.r[7] as u32).wrapping_add(0x20), 0u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[7] as u32).wrapping_add(0x1C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0764; return;
                } else {
                    cur_pc = 0x802E0704;
                }
            }
            0x802E0704 => {
                cyc += 6;
                n.r[2] = n.r32((n.r[7] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = 0x1u64;
                n.w32((n.r[7] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[7] as u32).wrapping_add(0x40), n.r[4] as u32);
                let b_taken = n.r[2] == 0u64;
                n.w32((n.r[7] as u32).wrapping_add(0x38), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0764; return;
                } else {
                    cur_pc = 0x802E071C;
                }
            }
            0x802E071C => {
                cyc += 5;
                n.r[14] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x8)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802E0748;
                } else {
                    cur_pc = 0x802E0730;
                }
            }
            0x802E0730 => {
                cyc += 3;
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E0768; return;
                } else {
                    cur_pc = 0x802E073C;
                }
            }
            0x802E073C => {
                cyc += 3;
                n.r[15] = n.r32((n.r[3] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[7] as u32).wrapping_add(0x24), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0764; return;
                } else {
                    cur_pc = 0x802E0748;
                }
            }
            0x802E0748 => {
                cyc += 2;
                let b_taken = n.r[4] != n.r[3];
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E0768; return;
                } else {
                    cur_pc = 0x802E0750;
                }
            }
            0x802E0750 => {
                cyc += 3;
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E0768; return;
                } else {
                    cur_pc = 0x802E075C;
                }
            }
            0x802E075C => {
                cyc += 3;
                n.r[24] = n.r32((n.r[3] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802E0764; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0764(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0764 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802E0768;
            }
            0x802E0768 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E0774 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.r[16] = n.r[4];
                n.r[19] = n.r[6];
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[7] as u32);
                n.r[10] = n.r[5];
                let b_taken = n.r[6] != 0u64;
                n.r[9] = n.r[8];
                if b_taken {
                    cur_pc = 0x802E07B0;
                } else {
                    cur_pc = 0x802E07A8;
                }
            }
            0x802E07A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0B04; return;
                } else {
                    cur_pc = 0x802E07B0;
                }
            }
            0x802E07B0 => {
                cyc += 6;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[2] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[3] < n.r[14] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E09D4; return;
                } else {
                    cur_pc = 0x802E07C8;
                }
            }
            0x802E07C8 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[18] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E09D4; return;
                } else {
                    cur_pc = 0x802E07D8;
                }
            }
            0x802E07D8 => {
                cyc += 2;
                let b_taken = (n.r[18] as i64) <= 0;
                n.r[17] = ((n.r[18] as u32) << 1) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0854; return;
                } else {
                    cur_pc = 0x802E07E0;
                }
            }
            0x802E07E0 => {
                cyc += 7;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[10] as u32);
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = n.r[17];
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E07FCu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e07fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E07FC => {
                cyc += 22;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = n.r[2] & 0x7u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[7] = ((n.r[17] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r[7] & 0x7u64;
                n.r[14] = ((n.r[7] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x8000000u64;
                n.r[11] = n.r[24] & 0xFFFFu64;
                n.r[12] = n.r[11] | n.r[1];
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r[15] & 0xFFFFu64;
                n.r[4] = n.r[9];
                n.r[11] = ((n.r[2] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x4000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.w32(n.r[4] as u32, n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0858;
                } else {
                    cur_pc = 0x802E0854;
                }
            }
            0x802E0854 => {
                cyc += 2;
                n.r[6] = 0u64;
                cur_pc = 0x802E0858;
            }
            0x802E0858 => {
                cyc += 13;
                n.r[12] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[1] = if (n.r[18] as i64) < (n.r[19] as i64) { 1 } else { 0 };
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[13] as u16);
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = ((n.r[2] as u32) << 1) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x44), n.r[24] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[8] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E09AC; return;
                } else {
                    cur_pc = 0x802E088C;
                }
            }
            0x802E088C => {
                cyc += 2;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x802E0890;
            }
            0x802E0890 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[19] = ((n.r[19] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E08AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E08A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e08a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E08A0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[11] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E08AC;
                } else {
                    cur_pc = 0x802E08A8;
                }
            }
            0x802E08A8 => {
                cyc += 2;
                n.w32((n.r[16] as u32).wrapping_add(0x24), n.r[11] as u32);
                cur_pc = 0x802E08AC;
            }
            0x802E08AC => {
                cyc += 6;
                n.r[12] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[16] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[19] < n.r[2] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[18] = n.r[2];
                if b_taken {
                    cur_pc = 0x802E08CC;
                } else {
                    cur_pc = 0x802E08C4;
                }
            }
            0x802E08C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = n.r[19];
                if b_taken {
                    cur_pc = 0x802E08CC;
                } else {
                    cur_pc = 0x802E08CC;
                }
            }
            0x802E08CC => {
                cyc += 9;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[17] = ((n.r[18] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = n.r[17];
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E08F0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E08F0 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[5] = n.r[2] & 0x7u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[3] = n.r[8] & 0x7u64;
                let b_taken = n.r[3] == 0u64;
                n.r[7] = ((n.r[17] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0914;
                } else {
                    cur_pc = 0x802E0908;
                }
            }
            0x802E0908 => {
                cyc += 3;
                n.r[14] = 0x8u64;
                let b_taken = 0u64 == 0u64;
                n.r[6] = ((n.r[14] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0918; return;
                } else {
                    cur_pc = 0x802E0914;
                }
            }
            0x802E0914 => {
                cyc += 2;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802E0918; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0918(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0918 => {
                cyc += 19;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r[7] & 0x7u64;
                n.r[13] = ((n.r[7] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFFFu64;
                n.r[3] = n.r[9];
                n.r[1] = 0x8000000u64;
                n.r[11] = n.r[24] | n.r[1];
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r[25] & 0xFFFFu64;
                n.r[4] = n.r[9];
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.w32(n.r[3] as u32, n.r[11] as u32);
                n.r[24] = ((n.r[2] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[15] = 0x4000000u64;
                n.w32(n.r[4] as u32, n.r[15] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[24] as u32);
                let b_taken = n.r[5] != 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0968;
                } else {
                    cur_pc = 0x802E0964;
                }
            }
            0x802E0964 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E09A0;
                } else {
                    cur_pc = 0x802E096C;
                }
            }
            0x802E0968 => {
                cyc += 2;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802E096C;
            }
            0x802E096C => {
                cyc += 14;
                n.r[1] = 0xFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & n.r[1];
                n.r[2] = n.r[9];
                n.r[1] = 0xA000000u64;
                n.r[15] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r[17] & 0xFFFFu64;
                n.r[11] = n.r[15] | n.r[24];
                n.r[25] = n.r[13] | n.r[1];
                n.w32(n.r[2] as u32, n.r[25] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802E09A0;
            }
            0x802E09A0 => {
                cyc += 3;
                n.r[1] = if (n.r[18] as i64) < (n.r[19] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E0890; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E09AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e09ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E09AC => {
                cyc += 9;
                n.r[12] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = ((n.r[19] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x44), n.r[15] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0B04; return;
                } else {
                    cur_pc = 0x802E09D0;
                }
            }
            0x802E09D0 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                cur_pc = 0x802E09D4;
            }
            0x802E09D4 => {
                cyc += 9;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[17] = ((n.r[19] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[4] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[3] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[18] as i64) >= 0;
                if b_taken {
                    n.r[1] = if (n.r[17] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                    cur_pc = 0x802E0A00;
                } else {
                    cur_pc = 0x802E09F8;
                }
            }
            0x802E09F8 => {
                cyc += 3;
                n.r[18] = 0u64;
                n.r[1] = if (n.r[17] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                cur_pc = 0x802E0A00;
            }
            0x802E0A00 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[1] = if (n.r[18] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                    cur_pc = 0x802E0A10;
                } else {
                    cur_pc = 0x802E0A08;
                }
            }
            0x802E0A08 => {
                cyc += 3;
                n.r[18] = n.r[17];
                n.r[1] = if (n.r[18] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                cur_pc = 0x802E0A10;
            }
            0x802E0A10 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.w32((n.r[16] as u32).wrapping_add(0x44), n.r[3] as u32);
                    n.cycles = cyc; n.pc = 0x802E0AC4; return;
                } else {
                    cur_pc = 0x802E0A18;
                }
            }
            0x802E0A18 => {
                cyc += 2;
                let b_taken = (n.r[19] as i64) <= 0;
                n.r[6] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0A98; return;
                } else {
                    cur_pc = 0x802E0A20;
                }
            }
            0x802E0A20 => {
                cyc += 7;
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = ((n.r[17] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[10] as u32);
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E0A3Cu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0a3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0A3C => {
                cyc += 23;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[6] = n.r[2] & 0x7u64;
                n.r[13] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r[7] & 0x7u64;
                n.r[11] = ((n.r[7] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x8000000u64;
                n.r[14] = n.r[13] & 0xFFFFu64;
                n.r[15] = n.r[14] | n.r[1];
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r[12] & 0xFFFFu64;
                n.r[4] = n.r[9];
                n.r[14] = ((n.r[2] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[13] = 0x4000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.w32(n.r[4] as u32, n.r[13] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0A98;
                } else {
                    cur_pc = 0x802E0A98;
                }
            }
            0x802E0A98 => {
                cyc += 10;
                n.r[15] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[24] as u16);
                n.r[11] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[17] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x38), n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[16] as u32).wrapping_add(0x44), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x802E0AC4;
                } else {
                    cur_pc = 0x802E0AC0;
                }
            }
            0x802E0AC0 => {
                cyc += 2;
                n.w32((n.r[16] as u32).wrapping_add(0x44), n.r[3] as u32);
                cur_pc = 0x802E0AC4;
            }
            0x802E0AC4 => {
                cyc += 2;
                let b_taken = n.r[18] == 0u64;
                n.r[3] = ((n.r[17] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0B00; return;
                } else {
                    cur_pc = 0x802E0ACC;
                }
            }
            0x802E0ACC => {
                cyc += 2;
                let b_taken = (n.r[3] as i64) >= 0;
                n.r[2] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0AD8; return;
                } else {
                    cur_pc = 0x802E0AD4;
                }
            }
            0x802E0AD4 => {
                cyc += 2;
                n.r[3] = 0u64;
                n.cycles = cyc; n.pc = 0x802E0AD8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0ad8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0AD8 => {
                cyc += 11;
                n.r[14] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & n.r[1];
                n.r[1] = 0x2000000u64;
                n.r[11] = n.r[24] | n.r[1];
                n.w32(n.r[2] as u32, n.r[11] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[18] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802E0B00;
            }
            0x802E0B00 => {
                cyc += 2;
                n.r[2] = n.r[9];
                cur_pc = 0x802E0B04;
            }
            0x802E0B04 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E0B20 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[21] as u32);
                n.r[14] = ((n.r[19] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.r[21] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.r[19] = ((n.r[14] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[17] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0BA8; return;
                } else {
                    cur_pc = 0x802E0B44;
                }
            }
            0x802E0B44 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[5] = n.r[17];
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E0B58u64;
                n.r[6] = n.r32((n.r[18] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0b58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0B58 => {
                cyc += 20;
                n.r[6] = n.r[2] & 0x7u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r[19] & 0xFFFFu64;
                n.r[1] = 0x8000000u64;
                n.r[15] = n.r[14] | n.r[1];
                n.r[24] = n.r[17] & 0x7u64;
                n.r[4] = n.r[16];
                n.r[25] = ((n.r[17] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[15] as u32);
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFFFu64;
                n.r[5] = n.r[16];
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = ((n.r[2] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x4000000u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0BAC;
                } else {
                    cur_pc = 0x802E0BA8;
                }
            }
            0x802E0BA8 => {
                cyc += 2;
                n.r[6] = 0u64;
                cur_pc = 0x802E0BAC;
            }
            0x802E0BAC => {
                cyc += 3;
                n.r[14] = n.r[20] & 0x2u64;
                let b_taken = n.r[14] == 0u64;
                n.r[2] = n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0BD8; return;
                } else {
                    cur_pc = 0x802E0BB8;
                }
            }
            0x802E0BB8 => {
                cyc += 9;
                n.r[15] = 0xF000000u64;
                n.w32(n.r[2] as u32, n.r[15] as u32);
                n.r[24] = n.r32((n.r[18] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[25] = n.r[24] & n.r[1];
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E0BD8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0bd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0BD8 => {
                cyc += 25;
                n.r[14] = ((n.r[19] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFFFu64;
                n.r[1] = 0x8000000u64;
                n.r[24] = n.r[15] | n.r[1];
                n.r[3] = n.r[16];
                n.w32(n.r[3] as u32, n.r[24] as u32);
                n.r[15] = ((n.r[22] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFFFu64;
                n.r[14] = ((n.r[21] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[14] | n.r[24];
                n.r[15] = n.r[20] & 0xFFu64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[1] = 0x1000000u64;
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r[14] | n.r[1];
                n.r[4] = n.r[16];
                n.w32(n.r[4] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[15] = n.r[25] & n.r[1];
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x40), 0u32);
                cur_pc = 0x802E0C38;
            }
            0x802E0C38 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = n.r[16];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0c4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0C4C => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[7] as u32);
                n.r[7] = n.r[5];
                n.r[23] = n.r[4];
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[30] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[5] as u32);
                n.r[8] = n.r[6];
                let b_taken = n.r[6] != 0u64;
                n.r[13] = 0u64;
                if b_taken {
                    cur_pc = 0x802E0C9C;
                } else {
                    cur_pc = 0x802E0C94;
                }
            }
            0x802E0C94 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E10BC; return;
                } else {
                    cur_pc = 0x802E0C9C;
                }
            }
            0x802E0C9C => {
                cyc += 24;
                n.r[14] = n.r32((n.r[23] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & n.r[1];
                n.r[1] = 0xB000000u64;
                n.r[24] = n.r[15] | n.r[1];
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[10] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & n.r[1];
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[3] = n.r32((n.r[23] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[23] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[25] = ((n.r[3] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = if n.r[4] < n.r[25] { 1 } else { 0 };
                let b_taken = n.r[9] == 0u64;
                n.r[15] = 0x10u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0D08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E0CFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0cfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0CFC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[23] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = if 0u64 < n.r[9] { 1 } else { 0 };
                n.r[9] = n.r[14];
                cur_pc = 0x802E0D08;
            }
            0x802E0D08 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x9u64;
                if b_taken {
                    cur_pc = 0x802E0D18;
                } else {
                    cur_pc = 0x802E0D10;
                }
            }
            0x802E0D10 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0D18;
                } else {
                    cur_pc = 0x802E0D18;
                }
            }
            0x802E0D18 => {
                cyc += 5;
                n.r[3] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[16] = n.r[10];
                n.r[18] = n.r[23];
                let b_taken = n.r[3] == 0u64;
                n.r[19] = 0u64;
                if b_taken {
                    cur_pc = 0x802E0D34;
                } else {
                    cur_pc = 0x802E0D2C;
                }
            }
            0x802E0D2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[6] = ((n.r[15] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0D34;
                } else {
                    cur_pc = 0x802E0D34;
                }
            }
            0x802E0D34 => {
                cyc += 3;
                n.r[4] = ((n.r[5] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802E0D44;
                } else {
                    cur_pc = 0x802E0D40;
                }
            }
            0x802E0D40 => {
                cyc += 2;
                n.r[4] = 0u64;
                cur_pc = 0x802E0D44;
            }
            0x802E0D44 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[30] = ((n.r[4] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0F4C; return;
                } else {
                    cur_pc = 0x802E0D4C;
                }
            }
            0x802E0D4C => {
                cyc += 14;
                n.r[30] = ((n.r[4] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                n.r[24] = ((n.r[30] as i32) >> 4) as i64 as u64;
                n.r[21] = n.r16(n.r[7] as u32) as i16 as i64 as u64;
                n.r[20] = n.r32((n.r[23] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r[9];
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[5] as u32);
                n.r[30] = n.r[24];
                n.r[31] = 0xFFFFFFFF802E0D84u64;
                n.r[22] = n.r[4];
                n.cycles = cyc; n.pc = 0x802E0B20; return;
            }
            0x802E0D84 => {
                cyc += 7;
                n.r[3] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                n.r[10] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0DB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E0DA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0da0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0DA0 => {
                cyc += 5;
                n.r[25] = n.r16(n.r[7] as u32) as i16 as i64 as u64;
                n.r[14] = ((n.r[3] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[7] as u32, n.r[15] as u16);
                if b_taken {
                    cur_pc = 0x802E0DC0;
                } else {
                    cur_pc = 0x802E0DB4;
                }
            }
            0x802E0DB4 => {
                cyc += 4;
                n.r[24] = n.r16(n.r[7] as u32) as i16 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w16(n.r[7] as u32, n.r[25] as u16);
                cur_pc = 0x802E0DC0;
            }
            0x802E0DC0 => {
                cyc += 15;
                n.r[2] = n.r32((n.r[23] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[23] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                n.r[14] = n.r[2] & 0xFu64;
                n.w32((n.r[23] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[25] = ((n.r[2] as u32) >> 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.w32((n.r[23] as u32).wrapping_add(0x38), n.r[2] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[6] = n.r16(n.r[7] as u32) as i16 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0F1C; return;
                } else {
                    cur_pc = 0x802E0DFC;
                }
            }
            0x802E0DFC => {
                cyc += 2;
                n.r[3] = ((n.r[5] as u32) << 1) as i32 as i64 as u64;
                cur_pc = 0x802E0E00;
            }
            0x802E0E00 => {
                cyc += 11;
                n.r[24] = ((n.r[30] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[23] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[7] = ((n.r[14] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFE0u64;
                n.r[15] = n.r[7] & n.r[1];
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r[15];
                let b_taken = n.r[2] == n.r[1];
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0E38; return;
                } else {
                    cur_pc = 0x802E0E2C;
                }
            }
            0x802E0E2C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[25] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0E38; return;
                } else {
                    cur_pc = 0x802E0E34;
                }
            }
            0x802E0E34 => {
                cyc += 2;
                n.w32((n.r[23] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802E0E38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0e38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0E38 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[23] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[23] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r[10];
                n.r[18] = n.r[23];
                n.r[2] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[2] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[21] = ((n.r[7] as u32) << 16) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0E60;
                } else {
                    cur_pc = 0x802E0E58;
                }
            }
            0x802E0E58 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = n.r[8];
                if b_taken {
                    cur_pc = 0x802E0E64;
                } else {
                    cur_pc = 0x802E0E60;
                }
            }
            0x802E0E60 => {
                cyc += 2;
                n.r[5] = n.r[2];
                cur_pc = 0x802E0E64;
            }
            0x802E0E64 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[21] as i32) >> 16) as i64 as u64;
                n.r[21] = n.r[24];
                n.r[4] = ((n.r[5] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                n.r[19] = 0u64;
                if b_taken {
                    cur_pc = 0x802E0E84;
                } else {
                    cur_pc = 0x802E0E80;
                }
            }
            0x802E0E80 => {
                cyc += 2;
                n.r[4] = 0u64;
                cur_pc = 0x802E0E84;
            }
            0x802E0E84 => {
                cyc += 16;
                n.r[20] = n.r32((n.r[23] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[30] = ((n.r[4] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                n.r[25] = ((n.r[30] as i32) >> 4) as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r[20] | 0x2u64;
                n.r[20] = n.r[14];
                n.r[17] = n.r[9];
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                n.r[30] = n.r[25];
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802E0EC4u64;
                n.r[22] = n.r[4];
                n.cycles = cyc; n.pc = 0x802E0B20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0ec4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0EC4 => {
                cyc += 22;
                n.r[15] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[1] = 0xFF0000u64;
                n.r[25] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r[24] & n.r[1];
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[1] = 0xA000000u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[15] = n.r[14] | n.r[1];
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[5] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = n.r[3] & 0xFFFFu64;
                n.w32(n.r[2] as u32, n.r[15] as u32);
                n.r[24] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r[24] | n.r[14];
                n.r[1] = if (n.r[5] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.r[10] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0E00; return;
                } else {
                    cur_pc = 0x802E0F1C;
                }
            }
            0x802E0F1C => {
                cyc += 12;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[23] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[2] = n.r[10];
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r[24] & 0xFu64;
                n.r[24] = n.r32((n.r[23] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x38), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[23] as u32).wrapping_add(0x44), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E10BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E0F4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0f4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0F4C => {
                cyc += 13;
                n.r[2] = n.r32((n.r[23] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = ((n.r[30] as i32) >> 4) as i64 as u64;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[30] = n.r[15];
                n.r[15] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                n.r[5] = ((n.r[30] as u32) << 4) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E0F84;
                } else {
                    cur_pc = 0x802E0F80;
                }
            }
            0x802E0F80 => {
                cyc += 2;
                n.r[3] = 0u64;
                cur_pc = 0x802E0F84;
            }
            0x802E0F84 => {
                cyc += 7;
                n.div(n.r[3] as i32, n.r[1] as i32);
                n.r[2] = n.lo;
                n.r[4] = ((n.r[2] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[16] = n.r[10];
                if b_taken {
                    cur_pc = 0x802E0FA4;
                } else {
                    cur_pc = 0x802E0FA0;
                }
            }
            0x802E0FA0 => {
                cyc += 2;
                n.r[4] = n.r[12];
                cur_pc = 0x802E0FA4;
            }
            0x802E0FA4 => {
                cyc += 5;
                n.r[24] = n.r[4] & 0xFu64;
                n.r[14] = ((n.r[4] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[6] = ((n.r[9] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1060; return;
                } else {
                    cur_pc = 0x802E0FB8;
                }
            }
            0x802E0FB8 => {
                cyc += 14;
                n.r[21] = n.r16(n.r[7] as u32) as i16 as i64 as u64;
                n.r[20] = n.r32((n.r[23] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[4] as u32);
                n.r[18] = n.r[23];
                n.r[22] = ((n.r[5] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r[6];
                n.r[31] = 0xFFFFFFFF802E0FF0u64;
                n.r[19] = 0u64;
                n.cycles = cyc; n.pc = 0x802E0B20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e0ff0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E0FF0 => {
                cyc += 9;
                n.r[3] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                n.r[10] = n.r[2];
                if b_taken {
                    cur_pc = 0x802E1028;
                } else {
                    cur_pc = 0x802E1014;
                }
            }
            0x802E1014 => {
                cyc += 5;
                n.r[15] = n.r16(n.r[7] as u32) as i16 as i64 as u64;
                n.r[25] = ((n.r[3] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[7] as u32, n.r[24] as u16);
                if b_taken {
                    cur_pc = 0x802E1034;
                } else {
                    cur_pc = 0x802E1028;
                }
            }
            0x802E1028 => {
                cyc += 4;
                n.r[14] = n.r16(n.r[7] as u32) as i16 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w16(n.r[7] as u32, n.r[15] as u16);
                cur_pc = 0x802E1034;
            }
            0x802E1034 => {
                cyc += 11;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[23] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r[24] & 0xFu64;
                n.r[24] = n.r32((n.r[23] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x38), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[23] as u32).wrapping_add(0x44), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802E1068;
                } else {
                    cur_pc = 0x802E1060;
                }
            }
            0x802E1060 => {
                cyc += 3;
                n.w32((n.r[23] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[23] as u32).wrapping_add(0x44), n.r[11] as u32);
                cur_pc = 0x802E1068;
            }
            0x802E1068 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                n.r[2] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E10B8; return;
                } else {
                    cur_pc = 0x802E1070;
                }
            }
            0x802E1070 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.w32((n.r[23] as u32).wrapping_add(0x3C), 0u32);
                if b_taken {
                    cur_pc = 0x802E1088;
                } else {
                    cur_pc = 0x802E1078;
                }
            }
            0x802E1078 => {
                cyc += 4;
                n.r[3] = ((n.r[12] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[3] as u32) << 1) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E108C; return;
                } else {
                    cur_pc = 0x802E1088;
                }
            }
            0x802E1088 => {
                cyc += 2;
                n.r[3] = 0u64;
                n.cycles = cyc; n.pc = 0x802E108C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e108c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E108C => {
                cyc += 12;
                n.r[25] = n.r16(n.r[7] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r[24] & n.r[1];
                n.r[1] = 0x2000000u64;
                n.r[15] = n.r[14] | n.r[1];
                n.r[25] = ((n.r[4] as u32) << 1) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.w32(n.r[2] as u32, n.r[15] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802E10B8;
            }
            0x802E10B8 => {
                cyc += 2;
                n.r[2] = n.r[10];
                cur_pc = 0x802E10BC;
            }
            0x802E10BC => {
                cyc += 12;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E10F0 => {
                cyc += 2;
                n.r[14] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x802E10F4;
            }
            0x802E10F4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0x9u64 { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[1] == 0u64;
                n.r[7] = n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E11B0; return;
                } else {
                    cur_pc = 0x802E1108;
                }
            }
            0x802E1108 => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x1E70)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1120 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[7] as u32, n.r[6] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E11C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E1128; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1128(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1128 => {
                cyc += 8;
                n.r[4] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.fpu_mtc1(4, 0u32);
                n.r[15] = 0x1u64;
                n.w32((n.r[7] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.w32((n.r[7] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[7] as u32).wrapping_add(0x1C), 0u32);
                let b_taken = n.r[4] == 0u64;
                n.fpu_swc1(4, (n.r[7] as u32).wrapping_add(0x20));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E11C8; return;
                } else {
                    cur_pc = 0x802E1148;
                }
            }
            0x802E1148 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = 0x4u64;
                n.r[6] = 0u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E115Cu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E115C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E11CC; return;
                } else {
                    cur_pc = 0x802E1164;
                }
            }
            0x802E1164 => {
                cyc += 5;
                n.r[4] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.w32((n.r[7] as u32).wrapping_add(0x30), n.r[24] as u32);
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E11CC; return;
                } else {
                    cur_pc = 0x802E1178;
                }
            }
            0x802E1178 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = 0x9u64;
                n.r[6] = 0u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E118Cu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E118C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E11CC; return;
                } else {
                    cur_pc = 0x802E1194;
                }
            }
            0x802E1194 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[6] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[7] as u32).wrapping_add(0x18));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E11C8; return;
                } else {
                    cur_pc = 0x802E11A4;
                }
            }
            0x802E11A4 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[7] as u32).wrapping_add(0x1C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E11C8; return;
                } else {
                    cur_pc = 0x802E11B0;
                }
            }
            0x802E11B0 => {
                cyc += 3;
                n.r[4] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E11CC; return;
                } else {
                    cur_pc = 0x802E11BC;
                }
            }
            0x802E11BC => {
                cyc += 3;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E11C8u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e11c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E11C8 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802E11CC;
            }
            0x802E11CC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E11DC => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[5] as u32);
                n.r[9] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[14] = 0x140u64;
                n.r[8] = n.r[4];
                n.r[10] = n.r[6];
                let b_taken = n.r[6] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x46), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x802E1208;
                } else {
                    cur_pc = 0x802E1200;
                }
            }
            0x802E1200 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E13D4; return;
                } else {
                    cur_pc = 0x802E1208;
                }
            }
            0x802E1208 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[8] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.fpu_lwc1(2, (n.r[8] as u32).wrapping_add(0x18));
                    n.cycles = cyc; n.pc = 0x802E127C; return;
                } else {
                    cur_pc = 0x802E1218;
                }
            }
            0x802E1218 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                n.r[25] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r[9];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x46)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1234u64;
                n.r[6] = n.r[10];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1234(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1234 => {
                cyc += 17;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[1] = 0xFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[12] = n.r[11] & n.r[1];
                n.r[1] = 0xA000000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = n.r[12] | n.r[1];
                n.w32(n.r[2] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = n.r[11] & 0xFFFFu64;
                n.r[24] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[5] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = n.r[25] | n.r[12];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E13D0; return;
                } else {
                    cur_pc = 0x802E1278;
                }
            }
            0x802E1278 => {
                cyc += 2;
                n.fpu_lwc1(2, (n.r[8] as u32).wrapping_add(0x18));
                cur_pc = 0x802E127C;
            }
            0x802E127C => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x1E48));
                n.fpu_s(33, 6, 2, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(60, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.r[1] = 0x47000000u64;
                    n.cycles = cyc; n.pc = 0x802E12AC; return;
                } else {
                    cur_pc = 0x802E129C;
                }
            }
            0x802E129C => {
                cyc += 5;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x1E40));
                n.fpu_swc1(8, (n.r[8] as u32).wrapping_add(0x18));
                n.fpu_lwc1(2, (n.r[8] as u32).wrapping_add(0x18));
                n.r[1] = 0x47000000u64;
                n.cycles = cyc; n.pc = 0x802E12AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e12ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E12AC => {
                cyc += 29;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[4] = n.r[9];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x46)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 2, 12);
                n.fpu_s(13, 16, 10, 0);
                n.r[15] = n.fpu_mfc1(16);
                n.fpu_mtc1(16, n.r[10] as u32);
                n.fpu_mtc1(18, n.r[15] as u32);
                n.fpu_w(32, 4, 18);
                n.fpu_w(32, 18, 16);
                n.fpu_swc1(4, (n.r[8] as u32).wrapping_add(0x18));
                n.fpu_lwc1(6, (n.r[8] as u32).wrapping_add(0x18));
                n.fpu_s(3, 8, 6, 12);
                n.fpu_lwc1(6, (n.r[8] as u32).wrapping_add(0x20));
                n.fpu_swc1(8, (n.r[8] as u32).wrapping_add(0x18));
                n.fpu_lwc1(10, (n.r[8] as u32).wrapping_add(0x18));
                n.fpu_s(2, 4, 10, 18);
                n.fpu_s(0, 0, 6, 4);
                n.fpu_s(13, 8, 0, 0);
                n.r[6] = n.fpu_mfc1(8);
                n.fpu_mtc1(16, n.r[6] as u32);
                n.fpu_w(32, 10, 16);
                n.fpu_s(1, 18, 0, 10);
                n.fpu_swc1(18, (n.r[8] as u32).wrapping_add(0x20));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                cur_pc = 0x802E131C;
            }
            0x802E131C => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[25] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802E132C;
            }
            0x802E132C => {
                cyc += 2;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1334u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1334(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1334 => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[1] = 0x47000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_lwc1(6, (n.r[8] as u32).wrapping_add(0x18));
                n.r[1] = 0x8000000u64;
                n.r[14] = n.r[13] & 0xFFFFu64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = n.r[14] | n.r[1];
                n.w32(n.r[2] as u32, n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 6, 4);
                n.r[13] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[14] = n.r[13] & 0xFFFFu64;
                n.r[24] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r[12] | n.r[14];
                n.fpu_s(13, 16, 8, 0);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[3] = n.fpu_mfc1(16);
                n.r[1] = 0x5000000u64;
                n.r[25] = n.r[11] & 0xFFu64;
                n.r[13] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = n.r[13] | n.r[1];
                n.r[14] = n.r[3] & 0xFFFFu64;
                n.r[15] = n.r[12] | n.r[14];
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.r[5] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802E13B4;
            }
            0x802E13B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E13BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802E13BC => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x24), 0u32);
                n.cycles = cyc; n.pc = 0x802E13D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e13d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E13D0 => {
                cyc += 2;
                n.r[2] = n.r[5];
                cur_pc = 0x802E13D4;
            }
            0x802E13D4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E13F0 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                n.r[14] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802E1410;
                } else {
                    cur_pc = 0x802E13F8;
                }
            }
            0x802E13F8 => {
                cyc += 7;
                n.r[15] = ((n.r[14] as u32) << (n.r[6] as u32 & 31)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_w(33, 6, 4);
                n.fpu_d(2, 12, 12, 6);
                cur_pc = 0x802E1410;
            }
            0x802E1410 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.fpu_d(6, 0, 12, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1418 => {
                cyc += 8;
                n.fpu_mtc1(3, 0u32);
                n.fpu_mtc1(2, 0u32);
                n.w32(n.r[6] as u32, 0u32);
                n.r[1] = 0x3FF00000u64;
                n.fpu_d(50, 0, 12, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(60, 0, 2, 12);
                    cur_pc = 0x802E1444;
                } else {
                    cur_pc = 0x802E1438;
                }
            }
            0x802E1438 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.fpu_d(6, 0, 12, 0);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1440 => {
                cyc += 2;
                n.fpu_d(60, 0, 2, 12);
                cur_pc = 0x802E1444;
            }
            0x802E1444 => {
                cyc += 5;
                n.fpu_mtc1(15, n.r[1] as u32);
                n.fpu_mtc1(14, 0u32);
                n.r[1] = 0x3FE00000u64;
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(7, 0, 12, 0);
                    n.cycles = cyc; n.pc = 0x802E1464; return;
                } else {
                    cur_pc = 0x802E1458;
                }
            }
            0x802E1458 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 0, 12, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1464; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E1460; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1460(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1460 => {
                cyc += 2;
                n.fpu_d(7, 0, 12, 0);
                cur_pc = 0x802E1464;
            }
            0x802E1464 => {
                cyc += 4;
                n.fpu_d(62, 0, 14, 0);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.r[1] = 0x3FE00000u64;
                    cur_pc = 0x802E14A4;
                } else {
                    cur_pc = 0x802E1474;
                }
            }
            0x802E1474 => {
                cyc += 4;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                cur_pc = 0x802E1480;
            }
            0x802E1480 => {
                cyc += 8;
                n.fpu_d(2, 0, 0, 16);
                n.r[14] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[15] as u32);
                n.fpu_d(62, 0, 14, 0);
                let b_taken = n.fpu_cond();
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E1480; return; }
                    cur_pc = 0x802E1480;
                } else {
                    cur_pc = 0x802E14A0;
                }
            }
            0x802E14A0 => {
                cyc += 2;
                n.r[1] = 0x3FE00000u64;
                cur_pc = 0x802E14A4;
            }
            0x802E14A4 => {
                cyc += 7;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(60, 0, 0, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(60, 0, 2, 12);
                    cur_pc = 0x802E14E0;
                } else {
                    cur_pc = 0x802E14C0;
                }
            }
            0x802E14C0 => {
                cyc += 2;
                n.fpu_d(0, 0, 0, 0);
                cur_pc = 0x802E14C4;
            }
            0x802E14C4 => {
                cyc += 6;
                n.r[24] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.fpu_d(60, 0, 0, 16);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[25] as u32);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.fpu_d(0, 0, 0, 0);
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E14C4; return; }
                    cur_pc = 0x802E14C4;
                } else {
                    cur_pc = 0x802E14DC;
                }
            }
            0x802E14DC => {
                cyc += 2;
                n.fpu_d(60, 0, 2, 12);
                cur_pc = 0x802E14E0;
            }
            0x802E14E0 => {
                cyc += 3;
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_d(7, 2, 0, 0);
                    n.cycles = cyc; n.pc = 0x802E14F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E14EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e14ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E14EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 2, 0, 0);
                if b_taken {
                    cur_pc = 0x802E14F8;
                } else {
                    cur_pc = 0x802E14F4;
                }
            }
            0x802E14F4 => {
                cyc += 2;
                n.fpu_d(7, 2, 0, 0);
                cur_pc = 0x802E14F8;
            }
            0x802E14F8 => {
                cyc += 3;
                n.fpu_d(6, 0, 2, 0);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1504 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[5] == n.r[2];
                n.r[7] = n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E15B0; return;
                } else {
                    cur_pc = 0x802E1518;
                }
            }
            0x802E1518 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[5] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x802E153C;
                } else {
                    cur_pc = 0x802E1524;
                }
            }
            0x802E1524 => {
                cyc += 2;
                let b_taken = n.r[5] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E155C; return;
                } else {
                    cur_pc = 0x802E152C;
                }
            }
            0x802E152C => {
                cyc += 2;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    n.r[4] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E158C; return;
                } else {
                    cur_pc = 0x802E1534;
                }
            }
            0x802E1534 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E15BC; return;
                } else {
                    cur_pc = 0x802E153C;
                }
            }
            0x802E153C => {
                cyc += 3;
                n.r[2] = n.r32((n.r[7] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.w32((n.r[7] as u32).wrapping_add(0x3C), n.r[6] as u32);
                    n.cycles = cyc; n.pc = 0x802E1554; return;
                } else {
                    cur_pc = 0x802E1548;
                }
            }
            0x802E1548 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[2] as u32, n.r[6] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1554; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E1550; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1550(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1550 => {
                cyc += 2;
                n.w32((n.r[7] as u32).wrapping_add(0x3C), n.r[6] as u32);
                cur_pc = 0x802E1554;
            }
            0x802E1554 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[7] as u32).wrapping_add(0x40), n.r[6] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E15D0; return;
                } else {
                    cur_pc = 0x802E155C;
                }
            }
            0x802E155C => {
                cyc += 5;
                n.r[4] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.w32((n.r[7] as u32).wrapping_add(0x48), 0u32);
                let b_taken = n.r[4] == 0u64;
                n.w16((n.r[7] as u32).wrapping_add(0x1A), n.r[2] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E15D0; return;
                } else {
                    cur_pc = 0x802E1570;
                }
            }
            0x802E1570 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = 0x4u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1580u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1580 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E15D4; return;
                } else {
                    cur_pc = 0x802E1588;
                }
            }
            0x802E1588 => {
                cyc += 2;
                n.r[4] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802E158C;
            }
            0x802E158C => {
                cyc += 3;
                n.w32((n.r[7] as u32).wrapping_add(0x48), n.r[2] as u32);
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E15D4; return;
                } else {
                    cur_pc = 0x802E1598;
                }
            }
            0x802E1598 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = 0x9u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E15A8u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E15A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E15D4; return;
                } else {
                    cur_pc = 0x802E15B0;
                }
            }
            0x802E15B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[7] as u32, n.r[6] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E15D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E15B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e15b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E15B8 => {
                cyc += 2;
                n.r[4] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802E15BC;
            }
            0x802E15BC => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    cur_pc = 0x802E15D4;
                } else {
                    cur_pc = 0x802E15C4;
                }
            }
            0x802E15C4 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E15D0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E15D0 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802E15D4;
            }
            0x802E15D4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E15E4 => {
                cyc += 2;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.fpu_mtc1(6, n.r[4] as u32);
                    n.cycles = cyc; n.pc = 0x802E1618; return;
                } else {
                    cur_pc = 0x802E15EC;
                }
            }
            0x802E15EC => {
                cyc += 5;
                n.fpu_s(62, 0, 14, 12);
                n.r[14] = 0xFFFFu64;
                n.r[2] = 0xFFFFFFFFFFFF8000u64;
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802E160C;
                } else {
                    cur_pc = 0x802E1600;
                }
            }
            0x802E1600 => {
                cyc += 3;
                n.w16(n.r[5] as u32, n.r[14] as u16);
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0x7FFFu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E160C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.w16(n.r[5] as u32, 0u64 as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1614 => {
                cyc += 2;
                n.fpu_mtc1(6, n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802E1618; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1618(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1618 => {
                cyc += 15;
                n.fpu_s(1, 4, 12, 14);
                n.r[1] = 0x40200000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_w(32, 8, 6);
                n.r[1] = 0x3F800000u64;
                n.fpu_s(3, 10, 4, 8);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 6, 10, 0);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(2, 8, 6, 4);
                n.fpu_d(32, 2, 8, 0);
                n.fpu_s(60, 0, 2, 10);
                n.fpu_s(6, 0, 2, 0);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.fpu_s(13, 4, 0, 0);
                    cur_pc = 0x802E1664;
                } else {
                    cur_pc = 0x802E1654;
                }
            }
            0x802E1654 => {
                cyc += 5;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(1, 0, 2, 6);
                n.fpu_s(13, 4, 0, 0);
                cur_pc = 0x802E1664;
            }
            0x802E1664 => {
                cyc += 16;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[3] = n.fpu_mfc1(4);
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x1D5C));
                n.r[24] = ((n.r[3] as u32) << 16) as i32 as i64 as u64;
                n.r[2] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.fpu_mtc1(8, n.r[2] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_s(1, 6, 0, 10);
                n.fpu_s(2, 8, 6, 4);
                n.fpu_s(13, 10, 8, 0);
                n.r[15] = n.fpu_mfc1(10);
                n.w16(n.r[5] as u32, n.r[15] as u16);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E16A4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[18] != 0u64;
                n.r[17] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E16BC;
                } else {
                    cur_pc = 0x802E16B4;
                }
            }
            0x802E16B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[20];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1934; return;
                } else {
                    cur_pc = 0x802E16BC;
                }
            }
            0x802E16BC => {
                cyc += 2;
                let b_taken = n.r[17] != 0u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E16E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E16C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e16c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E16C4 => {
                cyc += 7;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE29C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE294)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE268)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E16E0u64;
                n.r[7] = 0x175u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802E16E0 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[20] as u32);
                n.r[25] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r[17];
                n.r[5] = n.r[21];
                n.r[6] = n.r[18];
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E16FCu64;
                n.r[7] = n.r[22];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E16FC => {
                cyc += 31;
                n.r[14] = n.r16(n.r[21] as u32) as i16 as i64 as u64;
                n.r[1] = 0x8000000u64;
                n.r[20] = ((n.r[18] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFFFu64;
                n.r[24] = n.r[15] | n.r[1];
                n.w32(n.r[2] as u32, n.r[24] as u32);
                n.r[25] = n.r16(n.r[19] as u32) as i16 as i64 as u64;
                n.r[1] = 0x8080000u64;
                n.r[17] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x440)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[20] & 0xFFFFu64;
                n.r[14] = n.r[24] | n.r[25];
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r16(n.r[19] as u32) as i16 as i64 as u64;
                n.r[18] = n.r[17];
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x580)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0xFFFFu64;
                n.r[14] = n.r[25] | n.r[1];
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[3] = n.r16(n.r[19] as u32) as i16 as i64 as u64;
                n.r[15] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFFFu64;
                n.r[14] = ((n.r[3] as u32).wrapping_add(0x6C0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r[24] | n.r[15];
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[25] as u32);
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[14] = 0x3080000u64;
                    n.cycles = cyc; n.pc = 0x802E1910; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E1778; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1778(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1778 => {
                cyc += 20;
                n.r[24] = n.r16((n.r[16] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x38), 0u32);
                n.r[14] = n.r16((n.r[16] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x7A20)) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.multu(n.r[25] as u32, n.r[14] as u32);
                n.r[25] = n.r16((n.r[16] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[25] as u32);
                n.fpu_w(32, 14, 4);
                n.r[24] = n.lo;
                n.r[15] = ((n.r[24] as i32) >> 15) as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x28), n.r[15] as u16);
                n.r[14] = n.r16((n.r[16] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.fpu_mtc1(6, n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF802E17C8u64;
                n.fpu_w(32, 12, 6);
                n.cycles = cyc; n.pc = 0x802E15E4; return;
            }
            0x802E17C8 => {
                cyc += 22;
                n.r[24] = n.r16((n.r[16] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[16] as u32).wrapping_add(0x26), n.r[2] as u16);
                n.r[15] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x7B1E)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[16] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x2A)) as i32 as i64 as u64;
                n.multu(n.r[14] as u32, n.r[24] as u32);
                n.r[14] = n.r16((n.r[16] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.fpu_mtc1(8, n.r[14] as u32);
                n.fpu_w(32, 14, 8);
                n.r[15] = n.lo;
                n.r[25] = ((n.r[15] as i32) >> 15) as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x2E), n.r[25] as u16);
                n.r[24] = n.r16((n.r[16] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.fpu_mtc1(10, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802E1820u64;
                n.fpu_w(32, 12, 10);
                n.cycles = cyc; n.pc = 0x802E15E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1820(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1820 => {
                cyc += 33;
                n.r[15] = n.r16((n.r[16] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.w16((n.r[16] as u32).wrapping_add(0x2C), n.r[2] as u16);
                n.r[3] = n.r[17];
                n.r[1] = 0x9060000u64;
                n.r[25] = n.r[15] & 0xFFFFu64;
                n.r[14] = n.r[25] | n.r[1];
                n.w32(n.r[3] as u32, n.r[14] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r16((n.r[16] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r[17];
                n.r[1] = 0x9040000u64;
                n.r[15] = n.r[24] & 0xFFFFu64;
                n.r[25] = n.r[15] | n.r[1];
                n.w32(n.r[4] as u32, n.r[25] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r16((n.r[16] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0x9020000u64;
                n.r[24] = n.r[14] & 0xFFFFu64;
                n.r[15] = n.r[24] | n.r[1];
                n.r[5] = n.r[17];
                n.w32(n.r[5] as u32, n.r[15] as u32);
                n.r[14] = n.r16((n.r[16] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[16] as u32).wrapping_add(0x24)) as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = n.r[24] | n.r[25];
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r16((n.r[16] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[1] = 0x9000000u64;
                n.r[6] = n.r[17];
                n.cycles = cyc; n.pc = 0x802E18A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e18a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E18A0 => {
                cyc += 25;
                n.r[24] = n.r[15] & 0xFFFFu64;
                n.r[25] = n.r[24] | n.r[1];
                n.w32(n.r[6] as u32, n.r[25] as u32);
                n.r[15] = n.r16((n.r[16] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[16] as u32).wrapping_add(0x2A)) as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r[24] | n.r[14];
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r16((n.r[16] as u32).wrapping_add(0x20)) as i16 as i64 as u64;
                n.r[1] = 0x9080000u64;
                n.r[2] = n.r[17];
                n.r[24] = n.r[25] & 0xFFFFu64;
                n.r[14] = n.r[24] | n.r[1];
                n.w32(n.r[2] as u32, n.r[14] as u32);
                n.r[15] = n.r16((n.r[16] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[18] = n.r[17];
                n.r[25] = n.r[15] & 0xFFFFu64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = 0x3090000u64;
                n.w32(n.r[18] as u32, n.r[24] as u32);
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E1904u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802E1904 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[18] as u32).wrapping_add(0x4), n.r[2] as u32);
                if b_taken {
                    cur_pc = 0x802E1924;
                } else {
                    cur_pc = 0x802E190C;
                }
            }
            0x802E190C => {
                cyc += 2;
                n.r[14] = 0x3080000u64;
                cur_pc = 0x802E1910;
            }
            0x802E1910 => {
                cyc += 4;
                n.w32(n.r[18] as u32, n.r[14] as u32);
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E1920u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802E1920 => {
                cyc += 2;
                n.w32((n.r[18] as u32).wrapping_add(0x4), n.r[2] as u32);
                cur_pc = 0x802E1924;
            }
            0x802E1924 => {
                cyc += 5;
                n.r[15] = n.r16(n.r[21] as u32) as i16 as i64 as u64;
                n.r[2] = n.r[17];
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.w16(n.r[21] as u32, n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x802E1934; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1934(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1934 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1944 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E194C => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[30] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[16] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x20));
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[7] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0xBE), 0u64 as u16);
                n.w16((n.r[29] as u32).wrapping_add(0xCE), 0u64 as u16);
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[23] = n.r[4];
                n.r[1] = 0x3FC00000u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.r[14] = n.r32((n.r[23] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E1F3C; return;
                } else {
                    cur_pc = 0x802E19B8;
                }
            }
            0x802E19B8 => {
                cyc += 8;
                n.fpu_mtc1(23, n.r[1] as u32);
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(21, n.r[1] as u32);
                n.fpu_mtc1(22, 0u32);
                n.fpu_mtc1(20, 0u32);
                n.r[17] = 0x1u64;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E19D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e19d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E19D4 => {
                cyc += 9;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE1D0)) as i32 as i64 as u64;
                n.r[30] = ((n.r[14] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[30] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1F38; return;
                } else {
                    cur_pc = 0x802E19F8;
                }
            }
            0x802E19F8 => {
                cyc += 2;
                let b_taken = (n.r[30] as i64) >= 0;
                n.r[5] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802E1A14;
                } else {
                    cur_pc = 0x802E1A00;
                }
            }
            0x802E1A00 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE20C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE1FC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E1A14u64;
                n.r[7] = 0x68u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802E1A14 => {
                cyc += 3;
                n.r[1] = if (n.r[30] as i64) < (161i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802E1A3C;
                } else {
                    cur_pc = 0x802E1A20;
                }
            }
            0x802E1A20 => {
                cyc += 7;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE260)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE240)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE214)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E1A3Cu64;
                n.r[7] = 0x69u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802E1A3C => {
                cyc += 5;
                n.r[3] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[3] as u32).wrapping_add(0x8)) as u64;
                n.r[1] = if n.r[25] < 0x11u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1EA8; return;
                } else {
                    cur_pc = 0x802E1A50;
                }
            }
            0x802E1A50 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[1] as u32).wrapping_sub(0x1D58)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1A64 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[3] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[16] = n.r[3];
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E1A8C; return;
                } else {
                    cur_pc = 0x802E1A74;
                }
            }
            0x802E1A74 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r[23];
                n.r[5] = 0x8u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1A88u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1a88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1A88 => {
                cyc += 2;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802E1A8C;
            }
            0x802E1A8C => {
                cyc += 4;
                n.r[4] = n.r[23];
                n.r[5] = 0x5u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1A9Cu64;
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1A9C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r[23];
                n.r[5] = 0x9u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1AB0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1AB0 => {
                cyc += 27;
                n.w32((n.r[23] as u32).wrapping_add(0x38), n.r[17] as u32);
                n.w32((n.r[23] as u32).wrapping_add(0x30), 0u32);
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[3] = n.r16((n.r[16] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.multu(n.r[3] as u32, n.r[3] as u32);
                n.r[4] = n.lo;
                n.r[24] = ((n.r[4] as i32) >> 15) as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x1A), n.r[24] as u16);
                n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x12)) as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[23] as u32).wrapping_add(0x18), n.r[14] as u16);
                n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x13)) as u64;
                n.r[15] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x7A20)) as i16 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x20), n.r[24] as u16);
                n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x13)) as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = (0u32.wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x7B1E)) as i16 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x22), n.r[24] as u16);
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[2] = n.r16((n.r[23] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E1B2C; return;
                } else {
                    cur_pc = 0x802E1B1C;
                }
            }
            0x802E1B1C => {
                cyc += 3;
                n.w16((n.r[23] as u32).wrapping_add(0x1C), n.r[17] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[23] as u32).wrapping_add(0x1E), n.r[17] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1B70; return;
                } else {
                    cur_pc = 0x802E1B28;
                }
            }
            0x802E1B28 => {
                cyc += 2;
                n.r[2] = n.r16((n.r[23] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E1B2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1b2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1B2C => {
                cyc += 18;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[3] = n.r16((n.r[23] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[25] = ((n.r[2] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x7A20)) as i16 as i64 as u64;
                n.r[25] = (0u32.wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[3] as u32);
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = n.lo;
                n.r[14] = ((n.r[24] as i32) >> 15) as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x1C), n.r[14] as u16);
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x7B1E)) as i16 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[3] as u32);
                n.r[24] = n.lo;
                n.r[14] = ((n.r[24] as i32) >> 15) as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x1E), n.r[14] as u16);
                cur_pc = 0x802E1B70;
            }
            0x802E1B70 => {
                cyc += 3;
                n.r[25] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xBE)) as i16 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E1EF4; return;
                } else {
                    cur_pc = 0x802E1B7C;
                }
            }
            0x802E1B7C => {
                cyc += 8;
                n.fpu_lwc1(4, (n.r[16] as u32).wrapping_add(0xC));
                n.r[5] = 0x7u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xA4));
                n.r[4] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1B9Cu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1B9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xBE)) as i16 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1EF4; return;
                } else {
                    cur_pc = 0x802E1BA4;
                }
            }
            0x802E1BA4 => {
                cyc += 7;
                n.r[16] = n.r[23];
                n.r[21] = ((n.r[29] as u32).wrapping_add(0xCE)) as i32 as i64 as u64;
                n.r[19] = ((n.r[29] as u32).wrapping_add(0xBE)) as i32 as i64 as u64;
                n.r[18] = n.r[30];
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E1BC0u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E16A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1bc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1BC0 => {
                cyc += 8;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[2] as u32);
                n.r[15] = n.r32((n.r[23] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[23] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[17] = 0x1u64;
                n.r[5] = ((n.r[15] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[23] as u32).wrapping_add(0x30), n.r[5] as u32);
                if b_taken {
                    cur_pc = 0x802E1C40;
                } else {
                    cur_pc = 0x802E1BE0;
                }
            }
            0x802E1BE0 => {
                cyc += 24;
                n.r[2] = n.r16((n.r[23] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[3] = n.r16((n.r[23] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[14] = ((n.r[2] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x7A20)) as i16 as i64 as u64;
                n.r[14] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.multu(n.r[25] as u32, n.r[3] as u32);
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.r[24] = ((n.r[15] as i32) >> 15) as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x28), n.r[24] as u16);
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x7B1E)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[23] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.multu(n.r[25] as u32, n.r[3] as u32);
                n.w16((n.r[23] as u32).wrapping_add(0x1C), n.r[14] as u16);
                n.r[15] = n.lo;
                n.r[24] = ((n.r[15] as i32) >> 15) as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2E), n.r[24] as u16);
                n.r[25] = n.r16((n.r[23] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[23] as u32).wrapping_add(0x1E), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1D3C; return;
                } else {
                    cur_pc = 0x802E1C40;
                }
            }
            0x802E1C40 => {
                cyc += 13;
                n.r[15] = n.r16((n.r[23] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.r[3] = n.r16((n.r[23] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[4] = n.r16((n.r[23] as u32).wrapping_add(0x24)) as u64;
                n.fpu_mtc1(6, n.r[15] as u32);
                n.r[24] = ((n.r[3] as u32) << 16) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[24] as u32);
                n.fpu_mtc1(4, n.r[4] as u32);
                n.fpu_w(32, 12, 6);
                n.r[2] = n.r[5];
                n.r[1] = 0x4F800000u64;
                n.fpu_w(32, 10, 8);
                let b_taken = (n.r[4] as i64) >= 0;
                n.fpu_w(32, 6, 4);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1C80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E1C74; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1c74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1C74 => {
                cyc += 4;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 6, 6, 8);
                cur_pc = 0x802E1C80;
            }
            0x802E1C80 => {
                cyc += 28;
                n.fpu_s(0, 4, 10, 6);
                n.r[15] = n.r16((n.r[23] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.r[3] = n.r16((n.r[23] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.r[4] = n.r16((n.r[23] as u32).wrapping_add(0x2A)) as u64;
                n.fpu_s(33, 8, 4, 0);
                n.fpu_mtc1(4, n.r[2] as u32);
                n.fpu_d(3, 10, 8, 20);
                n.r[24] = ((n.r[3] as u32) << 16) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[1] = 0x4F800000u64;
                n.fpu_w(32, 8, 4);
                n.fpu_d(32, 6, 10, 0);
                n.fpu_s(2, 10, 6, 8);
                n.fpu_s(33, 8, 12, 0);
                n.fpu_s(33, 4, 10, 0);
                n.fpu_d(2, 6, 4, 22);
                n.fpu_d(0, 10, 8, 6);
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_mtc1(6, n.r[24] as u32);
                n.fpu_d(32, 12, 10, 0);
                n.fpu_w(32, 2, 8);
                n.fpu_s(13, 4, 12, 0);
                n.fpu_w(32, 10, 6);
                n.r[25] = n.fpu_mfc1(4);
                n.fpu_mtc1(4, n.r[4] as u32);
                n.w16((n.r[23] as u32).wrapping_add(0x1C), n.r[25] as u16);
                let b_taken = (n.r[4] as i64) >= 0;
                n.fpu_w(32, 8, 4);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1CFC; return;
                } else {
                    cur_pc = 0x802E1CF0;
                }
            }
            0x802E1CF0 => {
                cyc += 4;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 8, 8, 6);
                n.cycles = cyc; n.pc = 0x802E1CFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1cfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1CFC => {
                cyc += 17;
                n.fpu_s(0, 4, 10, 8);
                n.fpu_s(33, 6, 4, 0);
                n.fpu_mtc1(4, n.r[2] as u32);
                n.fpu_d(3, 10, 6, 20);
                n.fpu_w(32, 6, 4);
                n.fpu_d(32, 8, 10, 0);
                n.fpu_s(2, 10, 8, 6);
                n.fpu_s(33, 6, 2, 0);
                n.fpu_s(33, 4, 10, 0);
                n.fpu_d(2, 8, 4, 22);
                n.fpu_d(0, 10, 6, 8);
                n.fpu_d(32, 2, 10, 0);
                n.fpu_s(13, 4, 2, 0);
                n.r[25] = n.fpu_mfc1(4);
                n.w16((n.r[23] as u32).wrapping_add(0x1E), n.r[25] as u16);
                cur_pc = 0x802E1D3C;
            }
            0x802E1D3C => {
                cyc += 3;
                n.r[15] = n.r16((n.r[23] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.r[24] = n.r16((n.r[23] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                    cur_pc = 0x802E1D50;
                } else {
                    cur_pc = 0x802E1D48;
                }
            }
            0x802E1D48 => {
                cyc += 3;
                n.w16((n.r[23] as u32).wrapping_add(0x1C), n.r[17] as u16);
                n.r[24] = n.r16((n.r[23] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                cur_pc = 0x802E1D50;
            }
            0x802E1D50 => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.r[3] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                    cur_pc = 0x802E1D60;
                } else {
                    cur_pc = 0x802E1D58;
                }
            }
            0x802E1D58 => {
                cyc += 3;
                n.w16((n.r[23] as u32).wrapping_add(0x1E), n.r[17] as u16);
                n.r[3] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                cur_pc = 0x802E1D60;
            }
            0x802E1D60 => {
                cyc += 4;
                n.r[1] = 0xCu64;
                n.r[4] = n.r16((n.r[3] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    n.r[1] = 0xBu64;
                    cur_pc = 0x802E1D80;
                } else {
                    cur_pc = 0x802E1D70;
                }
            }
            0x802E1D70 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x18), n.r[14] as u16);
                n.r[4] = n.r16((n.r[3] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[1] = 0xBu64;
                cur_pc = 0x802E1D80;
            }
            0x802E1D80 => {
                cyc += 2;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    n.r[1] = 0x10u64;
                    n.cycles = cyc; n.pc = 0x802E1DB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E1D88; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1d88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1D88 => {
                cyc += 11;
                n.w32((n.r[23] as u32).wrapping_add(0x30), 0u32);
                n.r[2] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.multu(n.r[2] as u32, n.r[2] as u32);
                n.r[2] = n.lo;
                n.r[25] = ((n.r[2] as i32) >> 15) as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x1A), n.r[25] as u16);
                n.r[15] = n.r32((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[4] = n.r16((n.r[3] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[1] = 0x10u64;
                cur_pc = 0x802E1DB0;
            }
            0x802E1DB0 => {
                cyc += 2;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E1DEC;
                } else {
                    cur_pc = 0x802E1DB8;
                }
            }
            0x802E1DB8 => {
                cyc += 14;
                n.r[24] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x7A20)) as i16 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x20), n.r[25] as u16);
                n.r[15] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = (0u32.wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x7B1E)) as i16 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x22), n.r[25] as u16);
                cur_pc = 0x802E1DEC;
            }
            0x802E1DEC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[23] as u32).wrapping_add(0x38), n.r[17] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1EF0; return;
                } else {
                    cur_pc = 0x802E1DF4;
                }
            }
            0x802E1DF4 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[3] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[16] = n.r[3];
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E1E1C; return;
                } else {
                    cur_pc = 0x802E1E04;
                }
            }
            0x802E1E04 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r[23];
                n.r[5] = 0x8u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1E18u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1E18 => {
                cyc += 2;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E1E1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1e1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1E1C => {
                cyc += 4;
                n.r[4] = n.r[23];
                n.r[5] = 0x5u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1E2Cu64;
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1E2C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r[23];
                n.r[5] = 0x9u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1E40u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1E40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xBE)) as i16 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1EF4; return;
                } else {
                    cur_pc = 0x802E1E48;
                }
            }
            0x802E1E48 => {
                cyc += 7;
                n.r[16] = n.r[23];
                n.r[21] = ((n.r[29] as u32).wrapping_add(0xCE)) as i32 as i64 as u64;
                n.r[19] = ((n.r[29] as u32).wrapping_add(0xBE)) as i32 as i64 as u64;
                n.r[18] = n.r[30];
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E1E64u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E16A4; return;
            }
            0x802E1E64 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[2] as u32);
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[17] = 0x1u64;
                n.r[4] = n.r[23];
                n.r[5] = 0x4u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1E80u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1E80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xBE)) as i16 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1EF4; return;
                } else {
                    cur_pc = 0x802E1E88;
                }
            }
            0x802E1E88 => {
                cyc += 6;
                n.r[24] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0xD8), 0u32);
                n.r[31] = 0xFFFFFFFF802E1EA0u64;
                n.r[5] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D9C80; return;
            }
            0x802E1EA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xBE)) as i16 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1EF4; return;
                } else {
                    cur_pc = 0x802E1EA8;
                }
            }
            0x802E1EA8 => {
                cyc += 7;
                n.r[16] = n.r[23];
                n.r[21] = ((n.r[29] as u32).wrapping_add(0xCE)) as i32 as i64 as u64;
                n.r[19] = ((n.r[29] as u32).wrapping_add(0xBE)) as i32 as i64 as u64;
                n.r[18] = n.r[30];
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E1EC4u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E16A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1ec4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1EC4 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[2] as u32);
                n.r[14] = n.r32((n.r[23] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x30), n.r[15] as u32);
                n.r[17] = 0x1u64;
                n.r[4] = n.r[23];
                n.r[6] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E1EF0u64;
                n.r[5] = n.r16((n.r[3] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1EF0 => {
                cyc += 2;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xBE)) as i16 as i64 as u64;
                cur_pc = 0x802E1EF4;
            }
            0x802E1EF4 => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[30] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_sub(n.r[30] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xBE), n.r[15] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[24] as u32);
                n.r[4] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[23] as u32).wrapping_add(0x3C), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802E1F20;
                } else {
                    cur_pc = 0x802E1F1C;
                }
            }
            0x802E1F1C => {
                cyc += 2;
                n.w32((n.r[23] as u32).wrapping_add(0x40), 0u32);
                cur_pc = 0x802E1F20;
            }
            0x802E1F20 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E1F28u64;
                n.cycles = cyc; n.pc = 0x802D9D18; return;
            }
            0x802E1F28 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[25] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.r[25] = n.r32((n.r[23] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802E19D4; return;
                } else {
                    cur_pc = 0x802E1F38;
                }
            }
            0x802E1F38 => {
                cyc += 2;
                n.r[14] = n.r32((n.r[23] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                cur_pc = 0x802E1F3C;
            }
            0x802E1F3C => {
                cyc += 4;
                n.r[17] = 0x1u64;
                n.r[16] = n.r[23];
                let b_taken = n.r[17] != n.r[14];
                n.r[21] = ((n.r[29] as u32).wrapping_add(0xCE)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E1F74; return;
                } else {
                    cur_pc = 0x802E1F4C;
                }
            }
            0x802E1F4C => {
                cyc += 5;
                n.r[19] = ((n.r[29] as u32).wrapping_add(0xBE)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E1F60u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E16A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e1f60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E1F60 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[2] as u32);
                n.r[15] = n.r32((n.r[23] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[23] as u32).wrapping_add(0x30), n.r[24] as u32);
                cur_pc = 0x802E1F74;
            }
            0x802E1F74 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[23] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[23] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                    cur_pc = 0x802E1F90;
                } else {
                    cur_pc = 0x802E1F88;
                }
            }
            0x802E1F88 => {
                cyc += 3;
                n.w32((n.r[23] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                cur_pc = 0x802E1F90;
            }
            0x802E1F90 => {
                cyc += 14;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x28));
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E1FD0 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[5] != n.r[1];
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E1FF8;
                } else {
                    cur_pc = 0x802E1FDC;
                }
            }
            0x802E1FDC => {
                cyc += 8;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[2] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[6] as u32);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x14), n.r[8] as u32);
                cur_pc = 0x802E1FF8;
            }
            0x802E1FF8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

