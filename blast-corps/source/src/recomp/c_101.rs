// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802B0FC4 {
            if v_pc < 0x802B0814 {
                if v_pc < 0x802B0490 {
                    if v_pc < 0x802B0220 {
                        if v_pc >= 0x802B0010 && v_pc <= 0x802B00B0 { f_802b0010(n); }
                        else                         if v_pc >= 0x802B00C4 && v_pc <= 0x802B0164 { f_802b00c4(n); }
                        else                         if v_pc >= 0x802B0174 && v_pc <= 0x802B0210 { f_802b0174(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B0220 && v_pc <= 0x802B028C { f_802b0220(n); }
                        else                         if v_pc >= 0x802B02A0 && v_pc <= 0x802B032C { f_802b02a0(n); }
                        else                         if v_pc >= 0x802B0334 && v_pc <= 0x802B03B0 { f_802b0334(n); }
                        else                         if v_pc >= 0x802B03E4 && v_pc <= 0x802B0474 { f_802b03e4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B065C {
                        if v_pc >= 0x802B0490 && v_pc <= 0x802B04FC { f_802b0490(n); }
                        else                         if v_pc >= 0x802B0530 && v_pc <= 0x802B05DC { f_802b0530(n); }
                        else                         if v_pc >= 0x802B05E4 && v_pc <= 0x802B0658 { f_802b05e4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B065C && v_pc <= 0x802B06B4 { f_802b065c(n); }
                        else                         if v_pc >= 0x802B06C4 && v_pc <= 0x802B0704 { f_802b06c4(n); }
                        else                         if v_pc >= 0x802B070C && v_pc <= 0x802B070C { f_802b070c(n); }
                        else                         if v_pc >= 0x802B0788 && v_pc <= 0x802B0810 { f_802b0788(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802B0BFC {
                    if v_pc < 0x802B09E0 {
                        if v_pc >= 0x802B0814 && v_pc <= 0x802B08B0 { f_802b0814(n); }
                        else                         if v_pc >= 0x802B08BC && v_pc <= 0x802B0950 { f_802b08bc(n); }
                        else                         if v_pc >= 0x802B096C && v_pc <= 0x802B09DC { f_802b096c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B09E0 && v_pc <= 0x802B0A78 { f_802b09e0(n); }
                        else                         if v_pc >= 0x802B0A7C && v_pc <= 0x802B0AEC { f_802b0a7c(n); }
                        else                         if v_pc >= 0x802B0B00 && v_pc <= 0x802B0B80 { f_802b0b00(n); }
                        else                         if v_pc >= 0x802B0B90 && v_pc <= 0x802B0BF0 { f_802b0b90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B0DA0 {
                        if v_pc >= 0x802B0BFC && v_pc <= 0x802B0C98 { f_802b0bfc(n); }
                        else                         if v_pc >= 0x802B0CA8 && v_pc <= 0x802B0CE8 { f_802b0ca8(n); }
                        else                         if v_pc >= 0x802B0D44 && v_pc <= 0x802B0D8C { f_802b0d44(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B0DA0 && v_pc <= 0x802B0E20 { f_802b0da0(n); }
                        else                         if v_pc >= 0x802B0E2C && v_pc <= 0x802B0EAC { f_802b0e2c(n); }
                        else                         if v_pc >= 0x802B0ED4 && v_pc <= 0x802B0F64 { f_802b0ed4(n); }
                        else                         if v_pc >= 0x802B0F78 && v_pc <= 0x802B0FB0 { f_802b0f78(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802B1824 {
                if v_pc < 0x802B1408 {
                    if v_pc < 0x802B11A0 {
                        if v_pc >= 0x802B0FC4 && v_pc <= 0x802B0FC4 { f_802b0fc4(n); }
                        else                         if v_pc >= 0x802B1044 && v_pc <= 0x802B10D4 { f_802b1044(n); }
                        else                         if v_pc >= 0x802B10F0 && v_pc <= 0x802B1194 { f_802b10f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B11A0 && v_pc <= 0x802B1228 { f_802b11a0(n); }
                        else                         if v_pc >= 0x802B122C && v_pc <= 0x802B12C0 { f_802b122c(n); }
                        else                         if v_pc >= 0x802B12D4 && v_pc <= 0x802B135C { f_802b12d4(n); }
                        else                         if v_pc >= 0x802B1378 && v_pc <= 0x802B13D8 { f_802b1378(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B15D0 {
                        if v_pc >= 0x802B1408 && v_pc <= 0x802B146C { f_802b1408(n); }
                        else                         if v_pc >= 0x802B1498 && v_pc <= 0x802B151C { f_802b1498(n); }
                        else                         if v_pc >= 0x802B152C && v_pc <= 0x802B15C8 { f_802b152c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B15D0 && v_pc <= 0x802B1650 { f_802b15d0(n); }
                        else                         if v_pc >= 0x802B1684 && v_pc <= 0x802B1730 { f_802b1684(n); }
                        else                         if v_pc >= 0x802B1738 && v_pc <= 0x802B17B4 { f_802b1738(n); }
                        else                         if v_pc >= 0x802B17BC && v_pc <= 0x802B1814 { f_802b17bc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802B1C34 {
                    if v_pc < 0x802B19BC {
                        if v_pc >= 0x802B1824 && v_pc <= 0x802B1894 { f_802b1824(n); }
                        else                         if v_pc >= 0x802B18A0 && v_pc <= 0x802B192C { f_802b18a0(n); }
                        else                         if v_pc >= 0x802B1930 && v_pc <= 0x802B19B0 { f_802b1930(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B19BC && v_pc <= 0x802B1A44 { f_802b19bc(n); }
                        else                         if v_pc >= 0x802B1A58 && v_pc <= 0x802B1AE8 { f_802b1a58(n); }
                        else                         if v_pc >= 0x802B1AFC && v_pc <= 0x802B1B90 { f_802b1afc(n); }
                        else                         if v_pc >= 0x802B1B9C && v_pc <= 0x802B1C20 { f_802b1b9c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B1E10 {
                        if v_pc >= 0x802B1C34 && v_pc <= 0x802B1CCC { f_802b1c34(n); }
                        else                         if v_pc >= 0x802B1CDC && v_pc <= 0x802B1D54 { f_802b1cdc(n); }
                        else                         if v_pc >= 0x802B1D64 && v_pc <= 0x802B1E04 { f_802b1d64(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B1E10 && v_pc <= 0x802B1EB0 { f_802b1e10(n); }
                        else                         if v_pc >= 0x802B1EB4 && v_pc <= 0x802B1F40 { f_802b1eb4(n); }
                        else                         if v_pc >= 0x802B1F54 && v_pc <= 0x802B1FE8 { f_802b1f54(n); }
                        else                         if v_pc >= 0x802B1FF4 && v_pc <= 0x802B1FF4 { f_802b1ff4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802B0010 || nxt > 0x802B1FF4 { return; }
    }
}

pub fn f_802b0010(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0010 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B0024u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B0024 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B0038u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B0038 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B004Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B004C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B0060u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B0060 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B0074u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B0074 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B0088u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B0088 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B009Cu64;
                n.r[3] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B009C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B00B0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B00B0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B00C4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b00c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B00C4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B00D8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B00D8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B00ECu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B00EC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B0100u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B0100 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B0114u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B0114 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B0128u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B0128 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B013Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B013C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B0150u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B0150 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B0164u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B0164 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2390)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0174u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0174(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0174 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2390)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0184u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B0184 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2390)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0194u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802B0194 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2390)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B01A4u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802B01A4 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xD48u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x12Cu64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[31] = 0xFFFFFFFF802B01CCu64;
                n.r[5] = 0x36u64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            0x802B01CC => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B01DC => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDB40)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0240; return;
                } else {
                    cur_pc = 0x802B0200;
                }
            }
            0x802B0200 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0240; return;
                } else {
                    cur_pc = 0x802B0210;
                }
            }
            0x802B0210 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0240; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B0220; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0220(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0220 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0230u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B0230 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B0240;
                } else {
                    cur_pc = 0x802B023C;
                }
            }
            0x802B023C => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802B0240;
            }
            0x802B0240 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B0254 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDB40)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x2408)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x2404)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0284u64;
                n.r[6] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802B0284 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B028Cu64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802B028C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b02a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B02A0 => {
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
                cur_pc = 0x802B02D0;
            }
            0x802B02D0 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDB40)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFDBF0)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFDBEC)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                cur_pc = 0x802B0320;
            }
            0x802B0320 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B032Cu64;
                n.r[24] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802B032C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B0334u64;
                n.cycles = cyc; n.pc = 0x802B0B3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0334(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0334 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDBEC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDBF0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0360u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802B0360 => {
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
            0x802B03B0 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFDBEC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDBF0)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B03E4u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b03e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B03E4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B03F4 => {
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
                cur_pc = 0x802B0424;
            }
            0x802B0424 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0450u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDB40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B03B0; return;
            }
            0x802B0450 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802B0464;
                } else {
                    cur_pc = 0x802B045C;
                }
            }
            0x802B045C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B0464u64;
                n.cycles = cyc; n.pc = 0x802B07DC; return;
            }
            0x802B0464 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B046Cu64;
                n.cycles = cyc; n.pc = 0x802B0CE8; return;
            }
            0x802B046C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B0474u64;
                n.cycles = cyc; n.pc = 0x802B0C74; return;
            }
            0x802B0474 => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0x14u64;
                n.r[31] = 0xFFFFFFFF802B0490u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7834; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0490(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0490 => {
                cyc += 6;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x4650u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B04A8u64;
                n.r[23] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802B04A8 => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B04B4u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802B04B4 => {
                cyc += 5;
                n.r[1] = 0x44340000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B04C8u64;
                n.r[15] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802B04C8 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x23FC)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802B04E4;
                } else {
                    cur_pc = 0x802B04D8;
                }
            }
            0x802B04D8 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B04E4u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDC02)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802B04E4 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFDBF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B04FCu64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            0x802B04FC => {
                cyc += 13;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFDBEC)) as i32 as i64 as u64;
                n.r[25] = 0x2D0u64;
                n.r[30] = 0x2D0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0530u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0530(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0530 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDBF8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFDBFC)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B0574;
                } else {
                    cur_pc = 0x802B0558;
                }
            }
            0x802B0558 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802B056Cu64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B056C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B0588;
                } else {
                    cur_pc = 0x802B0574;
                }
            }
            0x802B0574 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802B0588u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B0588 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B0590u64;
                n.cycles = cyc; n.pc = 0x802B0B3C; return;
            }
            0x802B0590 => {
                cyc += 19;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDBEC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDBF0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5CE0)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x1u64;
                n.r[8] = 0x7u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[10] = 0x64u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B05DCu64;
                n.r[24] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802B05DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B05E4u64;
                n.r[24] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b05e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B05E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B05ECu64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802B05EC => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802B0608u64;
                n.r[24] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802B0608 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B0610u64;
                n.cycles = cyc; n.pc = 0x802B0AAC; return;
            }
            0x802B0610 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0704; return;
                } else {
                    cur_pc = 0x802B0620;
                }
            }
            0x802B0620 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B0628u64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            0x802B0628 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B0638u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x23FC), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802B0638 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B064C;
                } else {
                    cur_pc = 0x802B0648;
                }
            }
            0x802B0648 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802B064C;
            }
            0x802B064C => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B065C; return;
                } else {
                    cur_pc = 0x802B0658;
                }
            }
            0x802B0658 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B065C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b065c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B065C => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B0670;
                } else {
                    cur_pc = 0x802B0668;
                }
            }
            0x802B0668 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B0670;
            }
            0x802B0670 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B06C4; return;
                } else {
                    cur_pc = 0x802B0678;
                }
            }
            0x802B0678 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B06C4; return;
                } else {
                    cur_pc = 0x802B0684;
                }
            }
            0x802B0684 => {
                cyc += 4;
                n.w8((n.r[1] as u32).wrapping_sub(0x23FC), 0u64 as u8);
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) < 0;
                n.r[1] = if (n.r[2] as i64) < (70i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B06A4;
                } else {
                    cur_pc = 0x802B0694;
                }
            }
            0x802B0694 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B06B4;
                } else {
                    cur_pc = 0x802B069C;
                }
            }
            0x802B069C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x46u64;
                if b_taken {
                    cur_pc = 0x802B06B4;
                } else {
                    cur_pc = 0x802B06A4;
                }
            }
            0x802B06A4 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (-69i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B06B4;
                } else {
                    cur_pc = 0x802B06B0;
                }
            }
            0x802B06B0 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFBAu64;
                cur_pc = 0x802B06B4;
            }
            0x802B06B4 => {
                cyc += 4;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as i32) >> 1) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[2] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B070C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B06C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b06c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B06C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B06CCu64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802B06CC => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[31] = 0xFFFFFFFF802B06E0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2760));
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802B06E0 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x23FE), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802B06F4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            0x802B06F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B06FCu64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802B06FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B070C; return;
                } else {
                    cur_pc = 0x802B0704;
                }
            }
            0x802B0704 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x23FC), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802B070C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b070c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B070C => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDBEC)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDBF0)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[4] as u32);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x443C)) as i32 as i64 as u64;
                n.w16(n.r[6] as u32, n.r[5] as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x443E)) as i32 as i64 as u64;
                n.w16(n.r[6] as u32, n.r[5] as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802B0788u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0788(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0788 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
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
            0x802B07DC => {
                cyc += 3;
                n.r[20] = 0xFFFFFFFF80360000u64;
                n.r[20] = n.r16((n.r[20] as u32).wrapping_add(0x4452)) as u64;
                cur_pc = 0x802B07E4;
            }
            0x802B07E4 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.r[1] = if (n.r[20] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B0800;
                } else {
                    cur_pc = 0x802B07FC;
                }
            }
            0x802B07FC => {
                cyc += 2;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802B0800;
            }
            0x802B0800 => {
                cyc += 4;
                n.r[21] = 0x555u64;
                n.divu(n.r[20] as u32, n.r[21] as u32);
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0814; return;
                } else {
                    cur_pc = 0x802B0810;
                }
            }
            0x802B0810 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802B0810); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0814(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0814 => {
                cyc += 9;
                n.r[21] = n.hi;
                n.fpu_mtc1(0, n.r[21] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x275C));
                n.fpu_w(32, 0, 0);
                n.r[20] = n.lo;
                n.r[20] = n.lo;
                let b_taken = n.r[20] == 0u64;
                n.fpu_s(3, 0, 0, 2);
                if b_taken {
                    cur_pc = 0x802B0864;
                } else {
                    cur_pc = 0x802B0838;
                }
            }
            0x802B0838 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[20] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B0884;
                } else {
                    cur_pc = 0x802B0844;
                }
            }
            0x802B0844 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B085Cu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B085C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B089C;
                } else {
                    cur_pc = 0x802B0864;
                }
            }
            0x802B0864 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B087Cu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B087C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B089C;
                } else {
                    cur_pc = 0x802B0884;
                }
            }
            0x802B0884 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B089Cu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B089C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDC06)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B08BC; return;
                } else {
                    cur_pc = 0x802B08B0;
                }
            }
            0x802B08B0 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[8] as u32, n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0950; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B08BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b08bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B08BC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B08CCu64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B08CC => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B0950;
                } else {
                    cur_pc = 0x802B08D8;
                }
            }
            0x802B08D8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xC1A)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802B0900;
                } else {
                    cur_pc = 0x802B08EC;
                }
            }
            0x802B08EC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xC1B)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802B0950;
                } else {
                    cur_pc = 0x802B0900;
                }
            }
            0x802B0900 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDC00)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802B0950;
                } else {
                    cur_pc = 0x802B0914;
                }
            }
            0x802B0914 => {
                cyc += 7;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B0930u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B0930 => {
                cyc += 8;
                n.r[8] = 0xAu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x23FA), n.r[8] as u8);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x37u64;
                n.r[31] = 0xFFFFFFFF802B0950u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802B0950 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xC15)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[10] as u32) as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDC05)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B09B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B096C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b096c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B096C => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xC16)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[10] as u32) as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = if (n.r[9] as i64) < (50i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B09CC;
                } else {
                    cur_pc = 0x802B0980;
                }
            }
            0x802B0980 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B09A0;
                } else {
                    cur_pc = 0x802B0988;
                }
            }
            0x802B0988 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (50i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B09E0; return;
                } else {
                    cur_pc = 0x802B0998;
                }
            }
            0x802B0998 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B09E0; return;
                } else {
                    cur_pc = 0x802B09A0;
                }
            }
            0x802B09A0 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (51i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B09E0; return;
                } else {
                    cur_pc = 0x802B09B0;
                }
            }
            0x802B09B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B09E0; return;
                } else {
                    cur_pc = 0x802B09B8;
                }
            }
            0x802B09B8 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B09E0; return;
                } else {
                    cur_pc = 0x802B09C4;
                }
            }
            0x802B09C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B09E0; return;
                } else {
                    cur_pc = 0x802B09CC;
                }
            }
            0x802B09CC => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (101i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B09E0; return;
                } else {
                    cur_pc = 0x802B09DC;
                }
            }
            0x802B09DC => {
                cyc += 2;
                n.r[9] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802B09E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b09e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B09E0 => {
                cyc += 12;
                n.fpu_mtc1(2, n.r[9] as u32);
                n.r[1] = 0x42C80000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_w(32, 2, 2);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8(n.r[8] as u32, n.r[9] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[3] = 0x0u64;
                n.fpu_s(3, 2, 2, 4);
                n.r[31] = 0xFFFFFFFF802B0A10u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B0A10 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B0A38;
                } else {
                    cur_pc = 0x802B0A1C;
                }
            }
            0x802B0A1C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B0A30u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B0A30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B0A4C;
                } else {
                    cur_pc = 0x802B0A38;
                }
            }
            0x802B0A38 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B0A4Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B0A4C => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B0A58;
                } else {
                    cur_pc = 0x802B0A54;
                }
            }
            0x802B0A54 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B0A58;
            }
            0x802B0A58 => {
                cyc += 2;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0A7C; return;
                } else {
                    cur_pc = 0x802B0A60;
                }
            }
            0x802B0A60 => {
                cyc += 6;
                n.r[3] = 0xEu64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0A7C; return;
                } else {
                    cur_pc = 0x802B0A78;
                }
            }
            0x802B0A78 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802B0A78); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0a7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0A7C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B0A90u64;
                n.r[3] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B0A90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B0A98u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802B0A98 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B0AAC => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0AC4u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B0AC4 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0B2C; return;
                } else {
                    cur_pc = 0x802B0ACC;
                }
            }
            0x802B0ACC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B0AD4u64;
                n.r[2] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802BCD80; return;
            }
            0x802B0AD4 => {
                cyc += 2;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802B0AEC;
                } else {
                    cur_pc = 0x802B0ADC;
                }
            }
            0x802B0ADC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B0AE4u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802BCD80; return;
            }
            0x802B0AE4 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0B2C; return;
                } else {
                    cur_pc = 0x802B0AEC;
                }
            }
            0x802B0AEC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B0B00u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0b00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0B00 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD840)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B0B14u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B0B14 => {
                cyc += 7;
                n.r[21] = 0xAu64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x741C), n.r[21] as u8);
                n.r[21] = 0x258u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), n.r[21] as u32);
                cur_pc = 0x802B0B2C;
            }
            0x802B0B2C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B0B3C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDBF4)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B0B80;
                } else {
                    cur_pc = 0x802B0B6C;
                }
            }
            0x802B0B6C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDBF8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0B90; return;
                } else {
                    cur_pc = 0x802B0B80;
                }
            }
            0x802B0B80 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDBFC)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B0B90; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0b90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0B90 => {
                cyc += 15;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFDBEC)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFDBF0)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802B0BCCu64;
                n.r[23] = 0x1B58u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802B0BCC => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802B0BF0;
                } else {
                    cur_pc = 0x802B0BE0;
                }
            }
            0x802B0BE0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFDBF8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0BFC; return;
                } else {
                    cur_pc = 0x802B0BF0;
                }
            }
            0x802B0BF0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFDBFC)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B0BFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0bfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0BFC => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDBF4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDBEC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDBF0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0C44u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802B0C44 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDBF4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0C64u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802B0C64 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B0C74 => {
                cyc += 2;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                cur_pc = 0x802B0C78;
            }
            0x802B0C78 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0CB0; return;
                } else {
                    cur_pc = 0x802B0C88;
                }
            }
            0x802B0C88 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0CB0; return;
                } else {
                    cur_pc = 0x802B0C98;
                }
            }
            0x802B0C98 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B0CB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B0CA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0ca8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0CA8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2758));
                if b_taken {
                    cur_pc = 0x802B0CBC;
                } else {
                    cur_pc = 0x802B0CB0;
                }
            }
            0x802B0CB0 => {
                cyc += 4;
                n.r[1] = 0x40C00000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                cur_pc = 0x802B0CBC;
            }
            0x802B0CBC => {
                cyc += 11;
                n.r[14] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[14] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[19] = n.fpu_mfc1(0);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B0CE8 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF0)) as i32 as i64 as u64;
                n.r[1] = 0x40800000u64;
                n.fpu_lwc1(0, n.r[2] as u32);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF4)) as i32 as i64 as u64;
                n.fpu_s(2, 0, 0, 2);
                n.r[3] = 0x28u64;
                n.fpu_swc1(0, n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.r[3] = 0x3u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0d44(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0D44 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFDB40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0D60u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC7DC; return;
            }
            0x802B0D60 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B0D70 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFDB40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0D8Cu64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFDBE8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC85C; return;
            }
            0x802B0D8C => {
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

pub fn f_802b0da0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0DA0 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDFC4)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFC8)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFCC)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1400)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1400)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDFC8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDFCC)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B0E20u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802B0E20 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B0E2Cu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDF10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0e2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0E2C => {
                cyc += 33;
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFBC)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFC0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[9] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[9] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA2), n.r[9] as u8);
                n.r[9] = 0x1u64;
                cur_pc = 0x802B0EAC;
            }
            0x802B0EAC => {
                cyc += 10;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.w8((n.r[28] as u32).wrapping_add(0xA3), n.r[9] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFDFBC)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0ED4u64;
                n.r[24] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0ed4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0ED4 => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFDFC4)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFDFC8)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFDFCC)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B0F10u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802B0F10 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B0F24u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B0F24 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B0F38u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B0F38 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B0F4Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B0F4C => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B0F64u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B0F64 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B0F78u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0f78(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0F78 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B0F8Cu64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B0F8C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B0F9Cu64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802B0F9C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B0FB0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B0FB0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802B0FC4u64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b0fc4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B0FC4 => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF9Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2028), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802B1044; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1044(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1044 => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2026), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2027), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDFC4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x2u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B107Cu64;
                n.r[11] = 0x6590u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802B107C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x2u64;
                n.r[5] = 0x64u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802B1094u64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802B1094 => {
                cyc += 8;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B10B4u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B10B4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B10C8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B10C8 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B10D4u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802B152C; return;
            }
            0x802B10D4 => {
                cyc += 7;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x2034)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x2038)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B10F0u64;
                n.r[6] = 0x1400u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b10f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B10F0 => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDFC4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFCC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDFC8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1124u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802B1124 => {
                cyc += 11;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.w32((n.r[1] as u32).wrapping_add(0x7844), 0u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B1150 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDF10)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B11A4; return;
                } else {
                    cur_pc = 0x802B1174;
                }
            }
            0x802B1174 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B11A4; return;
                } else {
                    cur_pc = 0x802B1184;
                }
            }
            0x802B1184 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B11A4; return;
                } else {
                    cur_pc = 0x802B1194;
                }
            }
            0x802B1194 => {
                cyc += 3;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B11A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B11A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b11a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B11A0 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802B11A4;
            }
            0x802B11A4 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B11B8 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDF10)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x2038)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x2034)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B11ECu64;
                n.r[6] = 0x1400u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802B11EC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B11FCu64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802B11FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B1204u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802B1204 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B1210u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x2030)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802B1210 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B1228 => {
                cyc += 2;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.cycles = cyc; n.pc = 0x802B122C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b122c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B122C => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDF10)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0x1068u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0xBB8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802B1264;
            }
            0x802B1264 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x50u64;
                n.r[31] = 0xFFFFFFFF802B1278u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFDFD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802B1278 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2308)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B128Cu64;
                n.r[3] = 0x19u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B128C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2308)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B129Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B129C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2308)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B12ACu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802B12AC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802B12C0u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B12C0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802B12D4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b12d4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B12D4 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802B12F0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B12F0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802B1304u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B1304 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802B1318u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B1318 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802B1334u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B1334 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802B1348u64;
                n.r[3] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B1348 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802B135Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B135C => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802B1378u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1378(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1378 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B1394u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B1394 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B13B0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B13B0 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B13C8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B13C8 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B13D8 => {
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
                n.cycles = cyc; n.pc = 0x802B1408; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1408(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1408 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDF10)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFDFC0)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFDFBC)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                cur_pc = 0x802B1458;
            }
            0x802B1458 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1464u64;
                n.r[24] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802B1464 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B146Cu64;
                n.cycles = cyc; n.pc = 0x802B2768; return;
            }
            0x802B146C => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDFBC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFC0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1498u64;
                n.r[5] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1498(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1498 => {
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
            0x802B14E8 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFDFBC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDFC0)) as i32 as i64 as u64;
                n.r[7] = 0x2u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B151Cu64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802B151C => {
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

pub fn f_802b152c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B152C => {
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
                cur_pc = 0x802B155C;
            }
            0x802B155C => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1588u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFDF10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B14E8; return;
            }
            0x802B1588 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802B159C;
                } else {
                    cur_pc = 0x802B1594;
                }
            }
            0x802B1594 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B159Cu64;
                n.cycles = cyc; n.pc = 0x802B18F4; return;
            }
            0x802B159C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B15A4u64;
                n.cycles = cyc; n.pc = 0x802B2900; return;
            }
            0x802B15A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B15ACu64;
                n.cycles = cyc; n.pc = 0x802B28B8; return;
            }
            0x802B15AC => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0xCu64;
                n.r[31] = 0xFFFFFFFF802B15C8u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            0x802B15C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B15D0u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b15d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B15D0 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802B15E4;
                } else {
                    cur_pc = 0x802B15DC;
                }
            }
            0x802B15DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B15E4u64;
                n.cycles = cyc; n.pc = 0x802A77D0; return;
            }
            0x802B15E4 => {
                cyc += 6;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x59D8u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B15FCu64;
                n.r[23] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802B15FC => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1608u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802B1608 => {
                cyc += 5;
                n.r[1] = 0x42F00000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B161Cu64;
                n.r[15] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802B161C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x2028)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802B1638;
                } else {
                    cur_pc = 0x802B162C;
                }
            }
            0x802B162C => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B1638u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDFD4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802B1638 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFDFC0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1650u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            0x802B1650 => {
                cyc += 13;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFDFBC)) as i32 as i64 as u64;
                n.r[25] = 0x78u64;
                n.r[30] = 0x78u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802B1684u64;
                n.r[24] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1684(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1684 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFC8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFDFCC)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B16C8;
                } else {
                    cur_pc = 0x802B16AC;
                }
            }
            0x802B16AC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802B16C0u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B16C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B16DC;
                } else {
                    cur_pc = 0x802B16C8;
                }
            }
            0x802B16C8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802B16DCu64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B16DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B16E4u64;
                n.cycles = cyc; n.pc = 0x802B2768; return;
            }
            0x802B16E4 => {
                cyc += 17;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDFBC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFC0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5CF0)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1728u64;
                n.r[24] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802B1728 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B1730u64;
                n.r[24] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802B1730 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B1738u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1738(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1738 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802B1754u64;
                n.r[24] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802B1754 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1814; return;
                } else {
                    cur_pc = 0x802B1764;
                }
            }
            0x802B1764 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B176Cu64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            0x802B176C => {
                cyc += 6;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2028), n.r[2] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B1784u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2026), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802B1784 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B1798;
                } else {
                    cur_pc = 0x802B1794;
                }
            }
            0x802B1794 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802B1798;
            }
            0x802B1798 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B17A8;
                } else {
                    cur_pc = 0x802B17A4;
                }
            }
            0x802B17A4 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B17A8;
            }
            0x802B17A8 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B17BC; return;
                } else {
                    cur_pc = 0x802B17B4;
                }
            }
            0x802B17B4 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B17BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b17bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B17BC => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (400i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B17D4;
                } else {
                    cur_pc = 0x802B17C8;
                }
            }
            0x802B17C8 => {
                cyc += 4;
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2026), n.r[3] as u8);
                cur_pc = 0x802B17D4;
            }
            0x802B17D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B17DCu64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802B17DC => {
                cyc += 5;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[31] = 0xFFFFFFFF802B17F0u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802B17F0 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x202C), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802B1804u64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            0x802B1804 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B180Cu64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802B180C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1824; return;
                } else {
                    cur_pc = 0x802B1814;
                }
            }
            0x802B1814 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2028), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2026), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802B1824; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1824(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1824 => {
                cyc += 29;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFBC)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFC0)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[4] as u32);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x443C)) as i32 as i64 as u64;
                n.w16(n.r[6] as u32, n.r[5] as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x443E)) as i32 as i64 as u64;
                n.w16(n.r[6] as u32, n.r[5] as u16);
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x802B1894;
            }
            0x802B1894 => {
                cyc += 3;
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802B18A0u64;
                n.r[5] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b18a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B18A0 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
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
            0x802B18F4 => {
                cyc += 2;
                n.r[21] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                cur_pc = 0x802B18F8;
            }
            0x802B18F8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[21] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1930; return;
                } else {
                    cur_pc = 0x802B1908;
                }
            }
            0x802B1904 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                cur_pc = 0x802B1908;
            }
            0x802B1908 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[21] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B21EC; return;
                } else {
                    cur_pc = 0x802B1914;
                }
            }
            0x802B1914 => {
                cyc += 2;
                let b_taken = n.r[21] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2414; return;
                } else {
                    cur_pc = 0x802B191C;
                }
            }
            0x802B191C => {
                cyc += 2;
                let b_taken = n.r[21] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B25D4; return;
                } else {
                    cur_pc = 0x802B1924;
                }
            }
            0x802B1924 => {
                cyc += 2;
                let b_taken = n.r[21] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B26B4; return;
                } else {
                    cur_pc = 0x802B192C;
                }
            }
            0x802B192C => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802B192C); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1930(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1930 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1940u64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1940 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B1968;
                } else {
                    cur_pc = 0x802B194C;
                }
            }
            0x802B194C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B195Cu64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B195C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] != n.r[1];
                if b_taken {
                    cur_pc = 0x802B19A4;
                } else {
                    cur_pc = 0x802B1968;
                }
            }
            0x802B1968 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x202A)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x202A), n.r[9] as u16);
                let b_taken = n.r[9] == n.r[5];
                n.r[1] = 0x6u64;
                if b_taken {
                    cur_pc = 0x802B19A4;
                } else {
                    cur_pc = 0x802B1980;
                }
            }
            0x802B1980 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[5] = 0x4Eu64;
                if b_taken {
                    cur_pc = 0x802B1994;
                } else {
                    cur_pc = 0x802B1988;
                }
            }
            0x802B1988 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[9] != n.r[1];
                n.r[5] = 0x4Fu64;
                if b_taken {
                    cur_pc = 0x802B19A4;
                } else {
                    cur_pc = 0x802B1994;
                }
            }
            0x802B1994 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B19A4u64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802B19A4 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1C74; return;
                } else {
                    cur_pc = 0x802B19B0;
                }
            }
            0x802B19B0 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA3)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1B24; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B19BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b19bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B19BC => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B19D8u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B19D8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B19E8u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B19E8 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802B1A1C;
                } else {
                    cur_pc = 0x802B19F0;
                }
            }
            0x802B19F0 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1A00u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802B1A00 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1A14u64;
                n.r[3] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B1A14 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1AD4; return;
                } else {
                    cur_pc = 0x802B1A1C;
                }
            }
            0x802B1A1C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1A2Cu64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1A2C => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1A60; return;
                } else {
                    cur_pc = 0x802B1A34;
                }
            }
            0x802B1A34 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1A44u64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802B1A44 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B1A58u64;
                n.r[3] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1a58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1A58 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B1AD4;
                } else {
                    cur_pc = 0x802B1A60;
                }
            }
            0x802B1A60 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1A70u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1A70 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802B1AA4;
                } else {
                    cur_pc = 0x802B1A78;
                }
            }
            0x802B1A78 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1A88u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802B1A88 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B1A9Cu64;
                n.r[3] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B1A9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B1AD4;
                } else {
                    cur_pc = 0x802B1AA4;
                }
            }
            0x802B1AA4 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1AC0u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B1AC0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B1AD4u64;
                n.r[3] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B1AD4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1AE8u64;
                n.r[3] = 0x1Eu64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B1AE8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1AFCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1afc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1AFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1B10u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B1B10 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1B24u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B1B24 => {
                cyc += 6;
                n.r[2] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA3), n.r[2] as u8);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1B3Cu64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1B3C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B1B48;
                }
            }
            0x802B1B48 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1B58u64;
                n.r[2] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1B58 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B1B64;
                }
            }
            0x802B1B64 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1B74u64;
                n.r[2] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1B74 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B1B80;
                }
            }
            0x802B1B80 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1B90u64;
                n.r[2] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1B90 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B1B9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1b9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1B9C => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1BA8u64;
                n.r[5] = 0x1Eu64;
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            0x802B1BA8 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B1BB0;
                }
            }
            0x802B1BB0 => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1BBCu64;
                n.r[5] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            0x802B1BBC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1C3C; return;
                } else {
                    cur_pc = 0x802B1BC4;
                }
            }
            0x802B1BC4 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B1C04;
                } else {
                    cur_pc = 0x802B1BCC;
                }
            }
            0x802B1BCC => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1BE8u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B1BE8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802B1BFCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B1BFC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B1C04;
                }
            }
            0x802B1C04 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1C20u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B1C20 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802B1C34u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1c34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1C34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B1C3C;
                }
            }
            0x802B1C3C => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1C58u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B1C58 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802B1C6Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B1C6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B1C74;
                }
            }
            0x802B1C74 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA3)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1DEC; return;
                } else {
                    cur_pc = 0x802B1C84;
                }
            }
            0x802B1C84 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1CA0u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B1CA0 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1CB0u64;
                n.r[2] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1CB0 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1CE4; return;
                } else {
                    cur_pc = 0x802B1CB8;
                }
            }
            0x802B1CB8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802B1CCCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B1CCC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1CDCu64;
                n.r[2] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1cdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1CDC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1D9C; return;
                } else {
                    cur_pc = 0x802B1CE4;
                }
            }
            0x802B1CE4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1CF4u64;
                n.r[2] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1CF4 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802B1D28;
                } else {
                    cur_pc = 0x802B1CFC;
                }
            }
            0x802B1CFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802B1D10u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B1D10 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1D20u64;
                n.r[2] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802B1D20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1D9C; return;
                } else {
                    cur_pc = 0x802B1D28;
                }
            }
            0x802B1D28 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1D38u64;
                n.r[2] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1D38 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1D6C; return;
                } else {
                    cur_pc = 0x802B1D40;
                }
            }
            0x802B1D40 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802B1D54u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B1D54 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1D64u64;
                n.r[2] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1d64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1D64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B1D9C;
                } else {
                    cur_pc = 0x802B1D6C;
                }
            }
            0x802B1D6C => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1D88u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B1D88 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802B1D9Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B1D9C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1DB0u64;
                n.r[3] = 0x28u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B1DB0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1DC4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B1DC4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1DD8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B1DD8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1DECu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B1DEC => {
                cyc += 6;
                n.r[2] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA3), n.r[2] as u8);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1E04u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1E04 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B1E10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1e10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1E10 => {
                cyc += 6;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC35)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), 0u64 as u8);
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802B1E48;
                } else {
                    cur_pc = 0x802B1E28;
                }
            }
            0x802B1E28 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC1C)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802B1E68;
                } else {
                    cur_pc = 0x802B1E38;
                }
            }
            0x802B1E38 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC1D)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802B1E68;
                } else {
                    cur_pc = 0x802B1E48;
                }
            }
            0x802B1E48 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC1A)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802B1E68;
                } else {
                    cur_pc = 0x802B1E58;
                }
            }
            0x802B1E58 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC1B)) as u64;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1F78; return;
                } else {
                    cur_pc = 0x802B1E68;
                }
            }
            0x802B1E68 => {
                cyc += 4;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (150i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1F78; return;
                } else {
                    cur_pc = 0x802B1E78;
                }
            }
            0x802B1E78 => {
                cyc += 9;
                n.fpu_mtc1(2, 0u32);
                n.r[21] = 0x1u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1E9Cu64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B1E9C => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA2)) as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1EB4; return;
                } else {
                    cur_pc = 0x802B1EA8;
                }
            }
            0x802B1EA8 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1EE0; return;
                } else {
                    cur_pc = 0x802B1EB0;
                }
            }
            0x802B1EB0 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802B1EB0); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1eb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1EB4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B1EC8u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B1EC8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1ED8u64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802B1ED8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B1F04;
                } else {
                    cur_pc = 0x802B1EE0;
                }
            }
            0x802B1EE0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B1EF4u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B1EF4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1F04u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802B1F04 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1F18u64;
                n.r[3] = 0x23u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B1F18 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1F2Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B1F2C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1F40u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B1F40 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B1F54u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1f54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1F54 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_sub(0x2750));
                n.r[4] = 0x6u64;
                n.r[6] = 0x64u64;
                n.r[5] = n.fpu_mfc1(12);
                n.r[31] = 0xFFFFFFFF802B1F70u64;
                n.cycles = cyc; n.pc = 0x80278EB0; return;
            }
            0x802B1F70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B1F78;
                }
            }
            0x802B1F78 => {
                cyc += 6;
                n.r[21] = 0xFFFFFFFF80360000u64;
                n.r[21] = n.r64((n.r[21] as u32).wrapping_add(0x49D8));
                n.r[21] = ((n.r[21] as u32) >> 8) as i32 as i64 as u64;
                n.r[21] = n.r[21] & 0x2Fu64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802B1FB8;
                } else {
                    cur_pc = 0x802B1F90;
                }
            }
            0x802B1F90 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2984)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[9] = 0xEA60u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x2u64;
                n.r[12] = 0x2u64;
                n.r[13] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B1FB8u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B1FB8 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA2)) as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802B1FD0;
                } else {
                    cur_pc = 0x802B1FC4;
                }
            }
            0x802B1FC4 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2070; return;
                } else {
                    cur_pc = 0x802B1FCC;
                }
            }
            0x802B1FCC => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802B1FCC); return;
            }
            0x802B1FD0 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B1FE0u64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B1FE0 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2110; return;
                } else {
                    cur_pc = 0x802B1FE8;
                }
            }
            0x802B1FE8 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2010; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B1FF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b1ff4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B1FF4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B2008u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

