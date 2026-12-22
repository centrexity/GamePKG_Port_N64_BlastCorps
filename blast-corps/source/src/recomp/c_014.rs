// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80202FA0 {
            if v_pc < 0x802027CC {
                if v_pc < 0x80202380 {
                    if v_pc < 0x802021FC {
                        if v_pc >= 0x80202004 && v_pc <= 0x80202024 { f_80202004(n); }
                        else                         if v_pc >= 0x802020A4 && v_pc <= 0x80202100 { f_802020a4(n); }
                        else                         if v_pc >= 0x80202158 && v_pc <= 0x802021C8 { f_80202158(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802021FC && v_pc <= 0x8020223C { f_802021fc(n); }
                        else                         if v_pc >= 0x80202270 && v_pc <= 0x802022B8 { f_80202270(n); }
                        else                         if v_pc >= 0x802022EC && v_pc <= 0x8020234C { f_802022ec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8020255C {
                        if v_pc >= 0x80202380 && v_pc <= 0x8020241C { f_80202380(n); }
                        else                         if v_pc >= 0x8020242C && v_pc <= 0x802024B4 { f_8020242c(n); }
                        else                         if v_pc >= 0x802024C4 && v_pc <= 0x8020254C { f_802024c4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8020255C && v_pc <= 0x802025D0 { f_8020255c(n); }
                        else                         if v_pc >= 0x80202608 && v_pc <= 0x80202680 { f_80202608(n); }
                        else                         if v_pc >= 0x80202690 && v_pc <= 0x802026F8 { f_80202690(n); }
                        else                         if v_pc >= 0x80202730 && v_pc <= 0x802027C0 { f_80202730(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80202B80 {
                    if v_pc < 0x80202974 {
                        if v_pc >= 0x802027CC && v_pc <= 0x80202830 { f_802027cc(n); }
                        else                         if v_pc >= 0x80202854 && v_pc <= 0x802028D8 { f_80202854(n); }
                        else                         if v_pc >= 0x802028F0 && v_pc <= 0x80202960 { f_802028f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80202974 && v_pc <= 0x80202A14 { f_80202974(n); }
                        else                         if v_pc >= 0x80202A1C && v_pc <= 0x80202A94 { f_80202a1c(n); }
                        else                         if v_pc >= 0x80202AD0 && v_pc <= 0x80202B5C { f_80202ad0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80202D78 {
                        if v_pc >= 0x80202B80 && v_pc <= 0x80202C08 { f_80202b80(n); }
                        else                         if v_pc >= 0x80202C2C && v_pc <= 0x80202CC8 { f_80202c2c(n); }
                        else                         if v_pc >= 0x80202CD4 && v_pc <= 0x80202D70 { f_80202cd4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80202D78 && v_pc <= 0x80202DEC { f_80202d78(n); }
                        else                         if v_pc >= 0x80202E14 && v_pc <= 0x80202E48 { f_80202e14(n); }
                        else                         if v_pc >= 0x80202E60 && v_pc <= 0x80202EE4 { f_80202e60(n); }
                        else                         if v_pc >= 0x80202EFC && v_pc <= 0x80202F8C { f_80202efc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80203788 {
                if v_pc < 0x8020333C {
                    if v_pc < 0x80203168 {
                        if v_pc >= 0x80202FA0 && v_pc <= 0x80203024 { f_80202fa0(n); }
                        else                         if v_pc >= 0x80203030 && v_pc <= 0x802030D0 { f_80203030(n); }
                        else                         if v_pc >= 0x802030D8 && v_pc <= 0x80203158 { f_802030d8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80203168 && v_pc <= 0x802031F4 { f_80203168(n); }
                        else                         if v_pc >= 0x80203204 && v_pc <= 0x80203284 { f_80203204(n); }
                        else                         if v_pc >= 0x80203290 && v_pc <= 0x80203318 { f_80203290(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80203510 {
                        if v_pc >= 0x8020333C && v_pc <= 0x802033CC { f_8020333c(n); }
                        else                         if v_pc >= 0x802033D4 && v_pc <= 0x80203468 { f_802033d4(n); }
                        else                         if v_pc >= 0x80203474 && v_pc <= 0x80203500 { f_80203474(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80203510 && v_pc <= 0x802035A0 { f_80203510(n); }
                        else                         if v_pc >= 0x802035A8 && v_pc <= 0x80203634 { f_802035a8(n); }
                        else                         if v_pc >= 0x80203640 && v_pc <= 0x802036D4 { f_80203640(n); }
                        else                         if v_pc >= 0x802036DC && v_pc <= 0x8020374C { f_802036dc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80203BF8 {
                    if v_pc < 0x80203978 {
                        if v_pc >= 0x80203788 && v_pc <= 0x80203810 { f_80203788(n); }
                        else                         if v_pc >= 0x80203834 && v_pc <= 0x802038AC { f_80203834(n); }
                        else                         if v_pc >= 0x802038CC && v_pc <= 0x80203970 { f_802038cc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80203978 && v_pc <= 0x80203A00 { f_80203978(n); }
                        else                         if v_pc >= 0x80203A14 && v_pc <= 0x80203AA0 { f_80203a14(n); }
                        else                         if v_pc >= 0x80203AC0 && v_pc <= 0x80203B54 { f_80203ac0(n); }
                        else                         if v_pc >= 0x80203B64 && v_pc <= 0x80203BE8 { f_80203b64(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80203DD8 {
                        if v_pc >= 0x80203BF8 && v_pc <= 0x80203C90 { f_80203bf8(n); }
                        else                         if v_pc >= 0x80203CA0 && v_pc <= 0x80203D28 { f_80203ca0(n); }
                        else                         if v_pc >= 0x80203D30 && v_pc <= 0x80203DB8 { f_80203d30(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80203DD8 && v_pc <= 0x80203E7C { f_80203dd8(n); }
                        else                         if v_pc >= 0x80203E84 && v_pc <= 0x80203F08 { f_80203e84(n); }
                        else                         if v_pc >= 0x80203F1C && v_pc <= 0x80203F90 { f_80203f1c(n); }
                        else                         if v_pc >= 0x80203FA0 && v_pc <= 0x80203FF4 { f_80203fa0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80202004 || nxt > 0x80203FF4 { return; }
    }
}

pub fn f_80202004(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202004 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80202018u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80202018 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80202024u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801F8354; return;
            }
            0x80202024 => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4B82)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x4F70)) as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = n.r[24] | 0x9u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4EF0), n.r[13] as u16);
                n.r[12] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[9] | n.r[12];
                n.r[1] = 0x1000000u64;
                n.r[25] = n.r[5] | n.r[1];
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.cycles = cyc; n.pc = 0x802020A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802020a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802020A4 => {
                cyc += 4;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[31] = 0xFFFFFFFF802020B4u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802020B4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802020C8u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802020C8 => {
                cyc += 6;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = n.r[14] & 0xFFu64;
                n.r[1] = if (n.r[13] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x802020EC;
                } else {
                    cur_pc = 0x802020E0;
                }
            }
            0x802020E0 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80201EAC; return;
                } else {
                    cur_pc = 0x802020EC;
                }
            }
            0x802020EC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80202100 => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[13] = n.r[6];
                n.r[10] = n.r[7];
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
                n.r[14] = n.r[5];
                n.r[12] = n.r[6];
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r[7];
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r[4];
                n.r[31] = 0xFFFFFFFF80202158u64;
                n.r[11] = n.r[4];
                n.cycles = cyc; n.pc = 0x802A396C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202158(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202158 => {
                cyc += 28;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[14] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1770)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1770)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[8] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[4] = n.r[8];
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_sub(0x8), n.r[8] as u32);
                n.w32((n.r[10] as u32).wrapping_sub(0x8), n.r[3] as u32);
                n.r[8] = n.r32((n.r[18] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[3] as u32);
                n.r[2] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[18] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802021C8u64;
                n.r[4] = n.r[15];
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802021C8 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802021fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802021FC => {
                cyc += 16;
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
                n.r[8] = n.r[4];
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF8020223Cu64;
                n.r[3] = n.r[6];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x8020223C => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202270(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202270 => {
                cyc += 18;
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
                n.r[9] = n.r[4];
                n.r[3] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802022B8u64;
                n.r[8] = n.r[6];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802022B8 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802022ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802022EC => {
                cyc += 15;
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
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF80202328u64;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x80202328 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80202330u64;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x80202330 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80202338u64;
                n.r[3] = n.r[6];
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x80202338 => {
                cyc += 3;
                n.r[3] = n.r[7];
                n.r[31] = 0xFFFFFFFF80202344u64;
                n.fpu_lwc1(0, (n.r[29] as u32).wrapping_add(0x68));
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x80202344 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8020234Cu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x8020234C => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202380(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202380 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[1] = 0x5u64;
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
                let b_taken = n.r[4] == n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                if b_taken {
                    cur_pc = 0x802023CC;
                } else {
                    cur_pc = 0x802023B8;
                }
            }
            0x802023B8 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202454; return;
                } else {
                    cur_pc = 0x802023C4;
                }
            }
            0x802023C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020259C; return;
                } else {
                    cur_pc = 0x802023CC;
                }
            }
            0x802023CC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2208)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802023DCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802023DC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2208)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802023ECu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802023EC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2208)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802023FCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802023FC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2208)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020240Cu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x8020240C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x226C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020241Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x8020241C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x226C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020242Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020242c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020242C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x226C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020243Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x8020243C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x226C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020244Cu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x8020244C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020259C; return;
                } else {
                    cur_pc = 0x80202454;
                }
            }
            0x80202454 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80202464u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x80202464 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80202474u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x80202474 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80202484u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x80202484 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80202494u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x80202494 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802024A4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802024A4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802024B4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802024B4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802024C4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802024c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802024C4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802024D4u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802024D4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802024E4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802024E4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802024F4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802024F4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80202504u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x80202504 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80202514u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x80202514 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020259C; return;
                } else {
                    cur_pc = 0x8020251C;
                }
            }
            0x8020251C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2324)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020252Cu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x8020252C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2324)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020253Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x8020253C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2324)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020254Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x8020254C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2324)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020255Cu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020255c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020255C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2348)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020256Cu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x8020256C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2348)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020257Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x8020257C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2348)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020258Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x8020258C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2348)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020259Cu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x8020259C => {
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
            0x802025D0 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[1] = 0x5u64;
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
                let b_taken = n.r[4] == n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020261C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80202608; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202608(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202608 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x80202680;
                } else {
                    cur_pc = 0x80202614;
                }
            }
            0x80202614 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802026F8; return;
                } else {
                    cur_pc = 0x8020261C;
                }
            }
            0x8020261C => {
                cyc += 4;
                n.r[21] = n.r[5];
                n.r[1] = if (n.r[21] as i64) < (2048i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80202630;
                } else {
                    cur_pc = 0x8020262C;
                }
            }
            0x8020262C => {
                cyc += 2;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                cur_pc = 0x80202630;
            }
            0x80202630 => {
                cyc += 8;
                n.r[3] = 0x55u64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.fpu_mtc1(2, 0u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x80202654;
                } else {
                    cur_pc = 0x80202650;
                }
            }
            0x80202650 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80202650); return;
            }
            0x80202654 => {
                cyc += 4;
                n.r[3] = n.r[21];
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2208)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80202664u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A05A4; return;
            }
            0x80202664 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x226C)) as i32 as i64 as u64;
                n.r[3] = n.r[21];
                n.r[31] = 0xFFFFFFFF80202678u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A05A4; return;
            }
            0x80202678 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802026F8; return;
                } else {
                    cur_pc = 0x80202680;
                }
            }
            0x80202680 => {
                cyc += 4;
                n.r[21] = n.r[5];
                n.r[1] = if (n.r[21] as i64) < (853i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[21] as i64) < (2219i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802026A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80202690; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202690(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202690 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802026A0;
                } else {
                    cur_pc = 0x80202698;
                }
            }
            0x80202698 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFFCAB)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802026A4;
                } else {
                    cur_pc = 0x802026A0;
                }
            }
            0x802026A0 => {
                cyc += 2;
                n.r[21] = 0x0u64;
                cur_pc = 0x802026A4;
            }
            0x802026A4 => {
                cyc += 7;
                n.r[3] = 0x4Cu64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.fpu_mtc1(2, 0u32);
                n.r[21] = n.lo;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802026C4;
                } else {
                    cur_pc = 0x802026C0;
                }
            }
            0x802026C0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802026C0); return;
            }
            0x802026C4 => {
                cyc += 4;
                n.r[3] = n.r[21];
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21B8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802026D4u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A05A4; return;
            }
            0x802026D4 => {
                cyc += 5;
                n.r[4] = 0x32u64;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2190)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802026E8u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802026E8 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x21A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802026F8u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802026F8 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202730(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202730 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFED0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x130), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x128), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x1u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80202764;
                } else {
                    cur_pc = 0x8020275C;
                }
            }
            0x8020275C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020286C; return;
                } else {
                    cur_pc = 0x80202764;
                }
            }
            0x80202764 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8020276Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206130; return;
            }
            0x8020276C => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x80202780;
                } else {
                    cur_pc = 0x80202778;
                }
            }
            0x80202778 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020286C; return;
                } else {
                    cur_pc = 0x80202780;
                }
            }
            0x80202780 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x23), 0u64 as u8);
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x64)) as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202854; return;
                } else {
                    cur_pc = 0x80202794;
                }
            }
            0x80202794 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF802027A8u64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x802027A8 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802027C0;
                } else {
                    cur_pc = 0x802027B8;
                }
            }
            0x802027B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020286C; return;
                } else {
                    cur_pc = 0x802027C0;
                }
            }
            0x802027C0 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802027D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802027CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802027cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802027CC => {
                cyc += 3;
                n.r[11] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x802027E4;
                } else {
                    cur_pc = 0x802027D8;
                }
            }
            0x802027D8 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                cur_pc = 0x802027E4;
            }
            0x802027E4 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80202830;
                } else {
                    cur_pc = 0x802027F4;
                }
            }
            0x802027F4 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x28)) as u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8020281C;
                } else {
                    cur_pc = 0x80202810;
                }
            }
            0x80202810 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                cur_pc = 0x8020281C;
            }
            0x8020281C => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802027F4; return; }
                    cur_pc = 0x802027F4;
                } else {
                    cur_pc = 0x80202830;
                }
            }
            0x80202830 => {
                cyc += 9;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x23), n.r[13] as u8);
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x64)) as u64;
                n.r[14] = n.r[13] & 0xFFu64;
                n.r[1] = if (n.r[14] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202794; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80202854; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202854(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202854 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                cur_pc = 0x8020286C;
            }
            0x8020286C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80202880 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF80202894u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x802E2860; return;
            }
            0x80202894 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802028A0u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204ECC; return;
            }
            0x802028A0 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802028CC;
                } else {
                    cur_pc = 0x802028B0;
                }
            }
            0x802028B0 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x18)) as u64;
                n.r[24] = n.r[15] & 0x8000u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802028CC;
                } else {
                    cur_pc = 0x802028C0;
                }
            }
            0x802028C0 => {
                cyc += 3;
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802028D0;
                } else {
                    cur_pc = 0x802028CC;
                }
            }
            0x802028CC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                cur_pc = 0x802028D0;
            }
            0x802028D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802028D8u64;
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x802028D8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802028f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802028F0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFB78)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x488), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.r[31] = 0xFFFFFFFF80202908u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206130; return;
            }
            0x80202908 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x80202928;
                } else {
                    cur_pc = 0x8020291C;
                }
            }
            0x8020291C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80202924u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205ED4; return;
            }
            0x80202924 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                cur_pc = 0x80202928;
            }
            0x80202928 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8020293C;
                } else {
                    cur_pc = 0x80202934;
                }
            }
            0x80202934 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    cur_pc = 0x8020293C;
                }
            }
            0x8020293C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80202948u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80202FB4; return;
            }
            0x80202948 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80202960;
                } else {
                    cur_pc = 0x80202958;
                }
            }
            0x80202958 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    cur_pc = 0x80202960;
                }
            }
            0x80202960 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x484), 0u32);
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202C70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80202974; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202974(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202974 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80202994u64;
                n.r[6] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80202994 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802029AC;
                } else {
                    cur_pc = 0x802029A4;
                }
            }
            0x802029A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    cur_pc = 0x802029AC;
                }
            }
            0x802029AC => {
                cyc += 3;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x260)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202BA8; return;
                } else {
                    cur_pc = 0x802029B8;
                }
            }
            0x802029B8 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202BA8; return;
                } else {
                    cur_pc = 0x802029C4;
                }
            }
            0x802029C4 => {
                cyc += 12;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x262)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[24] = 0xFFu64;
                n.w16((n.r[29] as u32).wrapping_add(0x47C), n.r[15] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[24] as u8);
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x47C)) as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202AF8; return;
                } else {
                    cur_pc = 0x802029F4;
                }
            }
            0x802029F4 => {
                cyc += 5;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x47C)) as u64;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x64)) as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202AF8; return;
                } else {
                    cur_pc = 0x80202A08;
                }
            }
            0x80202A08 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x47D)) as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                n.r[1] = if (n.r[12] as i64) < (128i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202AF8; return;
                } else {
                    cur_pc = 0x80202A14;
                }
            }
            0x80202A14 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202AF8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80202A1C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202a1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202A1C => {
                cyc += 4;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x47C)) as u64;
                let b_taken = n.r[13] == n.r[14];
                if b_taken {
                    cur_pc = 0x80202A64;
                } else {
                    cur_pc = 0x80202A2C;
                }
            }
            0x80202A2C => {
                cyc += 6;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[14] as u8);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x27C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80202A44u64;
                n.r[7] = n.r[14];
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x80202A44 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x80202A64;
                } else {
                    cur_pc = 0x80202A54;
                }
            }
            0x80202A54 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x80202A64;
                } else {
                    cur_pc = 0x80202A5C;
                }
            }
            0x80202A5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    cur_pc = 0x80202A64;
                }
            }
            0x80202A64 => {
                cyc += 6;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x47C)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u16);
                n.r[31] = 0xFFFFFFFF80202A7Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80203168; return;
            }
            0x80202A7C => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[2] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202AF8; return;
                } else {
                    cur_pc = 0x80202A94;
                }
            }
            0x80202A94 => {
                cyc += 15;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x47D)) as u64;
                n.r[10] = 0x1u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x27C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r16(n.r[15] as u32) as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x47C)) as i32 as i64 as u64;
                n.w16(n.r[11] as u32, n.r[1] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x47C)) as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202AF8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80202AD0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202ad0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202AD0 => {
                cyc += 5;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x47C)) as u64;
                n.r[14] = n.r8((n.r[10] as u32).wrapping_add(0x64)) as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80202AF8;
                } else {
                    cur_pc = 0x80202AE4;
                }
            }
            0x80202AE4 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x47D)) as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                n.r[1] = if (n.r[25] as i64) < (128i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80202AF8;
                } else {
                    cur_pc = 0x80202AF0;
                }
            }
            0x80202AF0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202A1C; return;
                } else {
                    cur_pc = 0x80202AF8;
                }
            }
            0x80202AF8 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80202B14;
                } else {
                    cur_pc = 0x80202B04;
                }
            }
            0x80202B04 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x47C)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202C50; return;
                } else {
                    cur_pc = 0x80202B14;
                }
            }
            0x80202B14 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x260), 0u64 as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x25C), 0u32);
                n.w16((n.r[29] as u32).wrapping_add(0x262), 0u64 as u16);
                n.w8((n.r[29] as u32).wrapping_add(0x264), 0u64 as u8);
                n.w16((n.r[29] as u32).wrapping_add(0x266), 0u64 as u16);
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80202B5C;
                } else {
                    cur_pc = 0x80202B38;
                }
            }
            0x80202B38 => {
                cyc += 3;
                n.w8((n.r[15] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80202B44u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80202B44 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80202B5C;
                } else {
                    cur_pc = 0x80202B54;
                }
            }
            0x80202B54 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    cur_pc = 0x80202B5C;
                }
            }
            0x80202B5C => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[12] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80202B80u64;
                n.r[6] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202b80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202B80 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80202B98;
                } else {
                    cur_pc = 0x80202B90;
                }
            }
            0x80202B90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    cur_pc = 0x80202B98;
                }
            }
            0x80202B98 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202C50; return;
                } else {
                    cur_pc = 0x80202BA8;
                }
            }
            0x80202BA8 => {
                cyc += 3;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x260)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80202BC0;
                } else {
                    cur_pc = 0x80202BB4;
                }
            }
            0x80202BB4 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202C50; return;
                } else {
                    cur_pc = 0x80202BC0;
                }
            }
            0x80202BC0 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x260), 0u64 as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x25C), 0u32);
                n.w16((n.r[29] as u32).wrapping_add(0x262), 0u64 as u16);
                n.w8((n.r[29] as u32).wrapping_add(0x264), 0u64 as u8);
                n.w16((n.r[29] as u32).wrapping_add(0x266), 0u64 as u16);
                n.r[8] = n.r8((n.r[15] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80202C08;
                } else {
                    cur_pc = 0x80202BE4;
                }
            }
            0x80202BE4 => {
                cyc += 3;
                n.w8((n.r[15] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80202BF0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80202BF0 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80202C08;
                } else {
                    cur_pc = 0x80202C00;
                }
            }
            0x80202C00 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    cur_pc = 0x80202C08;
                }
            }
            0x80202C08 => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80202C2Cu64;
                n.r[6] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202c2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202C2C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80202C44;
                } else {
                    cur_pc = 0x80202C3C;
                }
            }
            0x80202C3C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    cur_pc = 0x80202C44;
                }
            }
            0x80202C44 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                cur_pc = 0x80202C50;
            }
            0x80202C50 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x484), n.r[8] as u32);
                n.r[12] = n.r32((n.r[15] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202974; return;
                } else {
                    cur_pc = 0x80202C70;
                }
            }
            0x80202C70 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x484), 0u32);
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202D30; return;
                } else {
                    cur_pc = 0x80202C84;
                }
            }
            0x80202C84 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80202CA4u64;
                n.r[6] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80202CA4 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80202CBC;
                } else {
                    cur_pc = 0x80202CB4;
                }
            }
            0x80202CB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    cur_pc = 0x80202CBC;
                }
            }
            0x80202CBC => {
                cyc += 3;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x260)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202D00; return;
                } else {
                    cur_pc = 0x80202CC8;
                }
            }
            0x80202CC8 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202D00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80202CD4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202cd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202CD4 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x262)) as u64;
                n.r[10] = n.r16((n.r[12] as u32).wrapping_add(0x62)) as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80202D00;
                } else {
                    cur_pc = 0x80202CEC;
                }
            }
            0x80202CEC => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[25] as u32).wrapping_add(0x23C), n.r[8] as u16);
                if b_taken {
                    cur_pc = 0x80202D10;
                } else {
                    cur_pc = 0x80202D00;
                }
            }
            0x80202D00 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x23C), 0u64 as u16);
                cur_pc = 0x80202D10;
            }
            0x80202D10 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x484), n.r[12] as u32);
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202C84; return;
                } else {
                    cur_pc = 0x80202D30;
                }
            }
            0x80202D30 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), 0u64 as u8);
                n.r[14] = n.r8((n.r[8] as u32).wrapping_add(0x64)) as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202F6C; return;
                } else {
                    cur_pc = 0x80202D44;
                }
            }
            0x80202D44 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x27C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80202D58u64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x80202D58 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202D78; return;
                } else {
                    cur_pc = 0x80202D68;
                }
            }
            0x80202D68 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202D78; return;
                } else {
                    cur_pc = 0x80202D70;
                }
            }
            0x80202D70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80202D78; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202d78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202D78 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80202D90;
                } else {
                    cur_pc = 0x80202D84;
                }
            }
            0x80202D84 => {
                cyc += 3;
                n.r[11] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x80202D9C;
                } else {
                    cur_pc = 0x80202D90;
                }
            }
            0x80202D90 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[9] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                cur_pc = 0x80202D9C;
            }
            0x80202D9C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x484), 0u32);
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80202DDC;
                } else {
                    cur_pc = 0x80202DAC;
                }
            }
            0x80202DAC => {
                cyc += 12;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x27C)) as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x37C), n.r[8] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x484), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80202DAC; return; }
                    cur_pc = 0x80202DAC;
                } else {
                    cur_pc = 0x80202DDC;
                }
            }
            0x80202DDC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202E14; return;
                } else {
                    cur_pc = 0x80202DEC;
                }
            }
            0x80202DEC => {
                cyc += 10;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[12] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x37C), n.r[15] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x484), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80202DEC; return; }
                    cur_pc = 0x80202DEC;
                } else {
                    n.cycles = cyc; n.pc = 0x80202E14; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202e14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202E14 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x484), 0u32);
                n.r[24] = n.r32((n.r[25] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202F1C; return;
                } else {
                    cur_pc = 0x80202E28;
                }
            }
            0x80202E28 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x23C)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[9] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[15] as u32) as u64;
                let b_taken = n.r[12] != n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202EFC; return;
                } else {
                    cur_pc = 0x80202E48;
                }
            }
            0x80202E48 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[15] as u32) as u64;
                n.r[25] = n.r16((n.r[14] as u32).wrapping_add(0x62)) as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202EFC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80202E60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202e60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202E60 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x27C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x23D)) as u64;
                n.r[12] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x23), n.r[9] as u8);
                n.r[1] = n.r16(n.r[15] as u32) as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x37C)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[1] as u16);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[1] = n.r16(n.r[8] as u32) as u64;
                n.r[11] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16(n.r[12] as u32, n.r[1] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = n.r16(n.r[9] as u32) as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x23C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16(n.r[11] as u32, n.r[1] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x23C)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[10] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[25] as u32) as u64;
                let b_taken = n.r[24] != n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202EFC; return;
                } else {
                    cur_pc = 0x80202EE4;
                }
            }
            0x80202EE4 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[25] as u32) as u64;
                n.r[9] = n.r16((n.r[11] as u32).wrapping_add(0x62)) as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80202E60; return; }
                    cur_pc = 0x80202E60;
                } else {
                    n.cycles = cyc; n.pc = 0x80202EFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202efc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202EFC => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x484)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x484), n.r[8] as u32);
                n.r[15] = n.r32((n.r[10] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202E28; return;
                } else {
                    cur_pc = 0x80202F1C;
                }
            }
            0x80202F1C => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x37C)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80202F30u64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x80202F30 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x480), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80202F48;
                } else {
                    cur_pc = 0x80202F40;
                }
            }
            0x80202F40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA4; return;
                } else {
                    cur_pc = 0x80202F48;
                }
            }
            0x80202F48 => {
                cyc += 9;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[25] as u8);
                n.r[9] = n.r8((n.r[14] as u32).wrapping_add(0x64)) as u64;
                n.r[11] = n.r[25] & 0xFFu64;
                n.r[1] = if (n.r[11] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202D44; return;
                } else {
                    cur_pc = 0x80202F6C;
                }
            }
            0x80202F6C => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80202F8C;
                } else {
                    cur_pc = 0x80202F78;
                }
            }
            0x80202F78 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[15] = n.r[8] | 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[10] as u32, n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80202FA0; return;
                } else {
                    cur_pc = 0x80202F8C;
                }
            }
            0x80202F8C => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFDu64;
                n.r[13] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[25] = n.r[13] & n.r[1];
                n.w32(n.r[24] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80202FA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80202fa0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80202FA0 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80202FA4;
            }
            0x80202FA4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x488)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80202FB4 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFED0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x130), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x12C), 0u32);
                cur_pc = 0x80202FC8;
            }
            0x80202FC8 => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x101), 0u64 as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80202FC8; return; }
                    cur_pc = 0x80202FC8;
                } else {
                    cur_pc = 0x80202FEC;
                }
            }
            0x80202FEC => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[9] = 0xFFu64;
                n.w8((n.r[10] as u32).wrapping_add(0x100), n.r[9] as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x123), 0u64 as u8);
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x64)) as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203154; return;
                } else {
                    cur_pc = 0x8020300C;
                }
            }
            0x8020300C => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x123)) as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80203024;
                } else {
                    cur_pc = 0x80203018;
                }
            }
            0x80203018 => {
                cyc += 3;
                n.r[14] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203030; return;
                } else {
                    cur_pc = 0x80203024;
                }
            }
            0x80203024 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x80203030; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203030(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203030 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80203044u64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x123)) as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x80203044 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x80203064;
                } else {
                    cur_pc = 0x80203054;
                }
            }
            0x80203054 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    cur_pc = 0x80203064;
                } else {
                    cur_pc = 0x8020305C;
                }
            }
            0x8020305C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203158; return;
                } else {
                    cur_pc = 0x80203064;
                }
            }
            0x80203064 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203130; return;
                } else {
                    cur_pc = 0x80203074;
                }
            }
            0x80203074 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r16(n.r[13] as u32) as u64;
                n.w16(n.r[9] as u32, n.r[1] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x120)) as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020311C; return;
                } else {
                    cur_pc = 0x802030A8;
                }
            }
            0x802030A8 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x120)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x123)) as u64;
                let b_taken = n.r[10] == n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020311C; return;
                } else {
                    cur_pc = 0x802030B8;
                }
            }
            0x802030B8 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x121)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[14] = ((n.r[12] as i32) >> 2) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802030D0;
                } else {
                    cur_pc = 0x802030C8;
                }
            }
            0x802030C8 => {
                cyc += 3;
                n.r[1] = ((n.r[12] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x802030D0;
            }
            0x802030D0 => {
                cyc += 2;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[9] = n.r[10] & 0x7u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802030E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802030D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802030d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802030D8 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802030E4;
                } else {
                    cur_pc = 0x802030E0;
                }
            }
            0x802030E0 => {
                cyc += 2;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                cur_pc = 0x802030E4;
            }
            0x802030E4 => {
                cyc += 7;
                n.r[13] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[24] as u32).wrapping_add(0x101)) as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[12] = n.r[11] & 0x7u64;
                if b_taken {
                    cur_pc = 0x8020310C;
                } else {
                    cur_pc = 0x80203100;
                }
            }
            0x80203100 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8020310C;
                } else {
                    cur_pc = 0x80203108;
                }
            }
            0x80203108 => {
                cyc += 2;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                cur_pc = 0x8020310C;
            }
            0x8020310C => {
                cyc += 5;
                n.r[10] = 0x1u64;
                n.r[9] = ((n.r[10] as u32) << (n.r[12] as u32 & 31)) as i32 as i64 as u64;
                n.r[14] = n.r[8] | n.r[9];
                n.w8((n.r[24] as u32).wrapping_add(0x101), n.r[14] as u8);
                cur_pc = 0x8020311C;
            }
            0x8020311C => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203074; return;
                } else {
                    cur_pc = 0x80203130;
                }
            }
            0x80203130 => {
                cyc += 9;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x123)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x123), n.r[11] as u8);
                n.r[8] = n.r8((n.r[12] as u32).wrapping_add(0x64)) as u64;
                n.r[10] = n.r[11] & 0xFFu64;
                n.r[1] = if (n.r[10] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020300C; return;
                } else {
                    cur_pc = 0x80203154;
                }
            }
            0x80203154 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80203158;
            }
            0x80203158 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203168(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203168 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x34)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x35)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[15] = ((n.r[14] as i32) >> 2) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802031A0;
                } else {
                    cur_pc = 0x80203198;
                }
            }
            0x80203198 => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x802031A0;
            }
            0x802031A0 => {
                cyc += 2;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[25] = n.r[24] & 0x7u64;
                if b_taken {
                    cur_pc = 0x802031B4;
                } else {
                    cur_pc = 0x802031A8;
                }
            }
            0x802031A8 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x802031B4;
                } else {
                    cur_pc = 0x802031B0;
                }
            }
            0x802031B0 => {
                cyc += 2;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                cur_pc = 0x802031B4;
            }
            0x802031B4 => {
                cyc += 7;
                n.r[8] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x23), 0u64 as u8);
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x64)) as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020333C; return;
                } else {
                    cur_pc = 0x802031D0;
                }
            }
            0x802031D0 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802031E8;
                } else {
                    cur_pc = 0x802031DC;
                }
            }
            0x802031DC => {
                cyc += 3;
                n.r[13] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x802031F4;
                } else {
                    cur_pc = 0x802031E8;
                }
            }
            0x802031E8 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                cur_pc = 0x802031F4;
            }
            0x802031F4 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[25] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020323C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80203204; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203204(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203204 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x101)) as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[12] = n.r[25] & 0x7u64;
                if b_taken {
                    cur_pc = 0x8020322C;
                } else {
                    cur_pc = 0x80203220;
                }
            }
            0x80203220 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8020322C;
                } else {
                    cur_pc = 0x80203228;
                }
            }
            0x80203228 => {
                cyc += 2;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                cur_pc = 0x8020322C;
            }
            0x8020322C => {
                cyc += 4;
                n.r[14] = ((n.r[13] as u32) << (n.r[12] as u32 & 31)) as i32 as i64 as u64;
                n.r[24] = n.r[11] & n.r[14];
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203318; return;
                } else {
                    cur_pc = 0x8020323C;
                }
            }
            0x8020323C => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x100)) as u64;
                let b_taken = n.r[15] == n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203290; return;
                } else {
                    cur_pc = 0x80203250;
                }
            }
            0x80203250 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80203264u64;
                n.r[7] = n.r[15];
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x80203264 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x80203284;
                } else {
                    cur_pc = 0x80203274;
                }
            }
            0x80203274 => {
                cyc += 2;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    cur_pc = 0x80203284;
                } else {
                    cur_pc = 0x8020327C;
                }
            }
            0x8020327C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203340; return;
                } else {
                    cur_pc = 0x80203284;
                }
            }
            0x80203284 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x100), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x80203290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203290(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203290 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x80203300;
                } else {
                    cur_pc = 0x802032A4;
                }
            }
            0x802032A4 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80203300;
                } else {
                    cur_pc = 0x802032B0;
                }
            }
            0x802032B0 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x34)) as u64;
                n.r[9] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[8] as u32) as u64;
                let b_taken = n.r[15] != n.r[10];
                if b_taken {
                    cur_pc = 0x802032DC;
                } else {
                    cur_pc = 0x802032D0;
                }
            }
            0x802032D0 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                cur_pc = 0x802032DC;
            }
            0x802032DC => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x80203300;
                } else {
                    cur_pc = 0x802032F4;
                }
            }
            0x802032F4 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802032B0; return; }
                    cur_pc = 0x802032B0;
                } else {
                    cur_pc = 0x80203300;
                }
            }
            0x80203300 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80203318;
                } else {
                    cur_pc = 0x80203310;
                }
            }
            0x80203310 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203340; return;
                } else {
                    cur_pc = 0x80203318;
                }
            }
            0x80203318 => {
                cyc += 9;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x23)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x23), n.r[8] as u8);
                n.r[25] = n.r8((n.r[10] as u32).wrapping_add(0x64)) as u64;
                n.r[15] = n.r[8] & 0xFFu64;
                n.r[1] = if (n.r[15] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802031D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8020333C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020333c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020333C => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x80203340;
            }
            0x80203340 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80203350 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF8020336Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = 0x802E2860; return;
            }
            0x8020336C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203378u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80203404; return;
            }
            0x80203378 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80203380u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x80203380 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80203394;
                } else {
                    cur_pc = 0x8020338C;
                }
            }
            0x8020338C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802033F4; return;
                } else {
                    cur_pc = 0x80203394;
                }
            }
            0x80203394 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, 0u32);
                n.r[31] = 0xFFFFFFFF802033BCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205ED4; return;
            }
            0x802033BC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802033D4; return;
                } else {
                    cur_pc = 0x802033CC;
                }
            }
            0x802033CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802033F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802033D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802033d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802033D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802033DCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802028F0; return;
            }
            0x802033DC => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[13] = n.r[12] | 0x1u64;
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                cur_pc = 0x802033F4;
            }
            0x802033F4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80203404 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.r[31] = 0xFFFFFFFF80203420u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80206EC0; return;
            }
            0x80203420 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203430u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80203430 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203444u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80203444 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203454u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80203454 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203468u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80203468 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x2F)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203474u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206FBC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203474(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203474 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x1E)) as u64;
                n.r[25] = n.r[24] & 0x1u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x802034A4;
                } else {
                    cur_pc = 0x80203490;
                }
            }
            0x80203490 => {
                cyc += 3;
                n.r[8] = n.r[24] & 0x2u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802034A4;
                } else {
                    cur_pc = 0x8020349C;
                }
            }
            0x8020349C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    cur_pc = 0x80203500;
                } else {
                    cur_pc = 0x802034A4;
                }
            }
            0x802034A4 => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802034D0;
                } else {
                    cur_pc = 0x802034C0;
                }
            }
            0x802034C0 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[15] = n.r[14] & 0x1u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802034D8;
                } else {
                    cur_pc = 0x802034D0;
                }
            }
            0x802034D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80203500;
                } else {
                    cur_pc = 0x802034D8;
                }
            }
            0x802034D8 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x1E)) as u64;
                n.r[9] = n.r[8] & 0x4u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802034FC;
                } else {
                    cur_pc = 0x802034F4;
                }
            }
            0x802034F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x4u64;
                if b_taken {
                    cur_pc = 0x80203500;
                } else {
                    cur_pc = 0x802034FC;
                }
            }
            0x802034FC => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                cur_pc = 0x80203500;
            }
            0x80203500 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203510(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203510 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFD88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x27C), n.r[5] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x27E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x278), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x280), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x284), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x268), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x260), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x3A), 0u64 as u8);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                if b_taken {
                    cur_pc = 0x8020354C;
                } else {
                    cur_pc = 0x80203540;
                }
            }
            0x80203540 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x280)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80203554;
                } else {
                    cur_pc = 0x8020354C;
                }
            }
            0x8020354C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x80203554;
                }
            }
            0x80203554 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFF)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[8] = ((n.r[25] as i32) >> 8) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80203570;
                } else {
                    cur_pc = 0x80203568;
                }
            }
            0x80203568 => {
                cyc += 3;
                n.r[1] = ((n.r[25] as u32).wrapping_add(0xFF)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 8) as i64 as u64;
                cur_pc = 0x80203570;
            }
            0x80203570 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x25C), n.r[8] as u32);
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[11] = n.r[10] & 0x1u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x8020358C;
                } else {
                    cur_pc = 0x80203584;
                }
            }
            0x80203584 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x8020358C;
                }
            }
            0x8020358C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80203594u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206130; return;
            }
            0x80203594 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802035A8; return;
                } else {
                    cur_pc = 0x802035A0;
                }
            }
            0x802035A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802035A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802035a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802035A8 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x288)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x290)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x27E)) as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x280)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x284)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF802035CCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80204550; return;
            }
            0x802035CC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x260), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                n.r[1] = 0x5u64;
                if b_taken {
                    cur_pc = 0x802035EC;
                } else {
                    cur_pc = 0x802035DC;
                }
            }
            0x802035DC => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802035EC;
                } else {
                    cur_pc = 0x802035E4;
                }
            }
            0x802035E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x802035EC;
                }
            }
            0x802035EC => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x290)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x80203608;
                } else {
                    cur_pc = 0x80203600;
                }
            }
            0x80203600 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x9u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x80203608;
                }
            }
            0x80203608 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203614u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80202730; return;
            }
            0x80203614 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x260), n.r[2] as u32);
                n.r[1] = if (n.r[8] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80203634;
                } else {
                    cur_pc = 0x8020362C;
                }
            }
            0x8020362C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x7u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x80203634;
                }
            }
            0x80203634 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203980; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80203640; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203640(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203640 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x290)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80203660u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80204550; return;
            }
            0x80203660 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x260), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x5u64;
                if b_taken {
                    cur_pc = 0x80203680;
                } else {
                    cur_pc = 0x80203670;
                }
            }
            0x80203670 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    cur_pc = 0x80203680;
                } else {
                    cur_pc = 0x80203678;
                }
            }
            0x80203678 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x80203680;
                }
            }
            0x80203680 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x290)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[13] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x8020369C;
                } else {
                    cur_pc = 0x80203694;
                }
            }
            0x80203694 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x8020369C;
                }
            }
            0x8020369C => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3B), 0u64 as u8);
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x64)) as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203834; return;
                } else {
                    cur_pc = 0x802036B0;
                }
            }
            0x802036B0 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF802036C4u64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x802036C4 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x260), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802036DC; return;
                } else {
                    cur_pc = 0x802036D4;
                }
            }
            0x802036D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802036DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802036dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802036DC => {
                cyc += 11;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x270)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x26C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203708u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80203994; return;
            }
            0x80203708 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x260), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80203720;
                } else {
                    cur_pc = 0x80203718;
                }
            }
            0x80203718 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x80203720;
                }
            }
            0x80203720 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203810; return;
                } else {
                    cur_pc = 0x80203730;
                }
            }
            0x80203730 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8020374C;
                } else {
                    cur_pc = 0x8020373C;
                }
            }
            0x8020373C => {
                cyc += 4;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2D), n.r[11] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802037A0; return;
                } else {
                    cur_pc = 0x8020374C;
                }
            }
            0x8020374C => {
                cyc += 15;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x5C), n.r[14] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[10] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x5D), n.r[8] as u8);
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x3A)) as u64;
                n.r[31] = 0xFFFFFFFF80203788u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203788(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203788 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x260), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802037A0;
                } else {
                    cur_pc = 0x80203798;
                }
            }
            0x80203798 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x802037A0;
                }
            }
            0x802037A0 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x264), 0u32);
                cur_pc = 0x802037A4;
            }
            0x802037A4 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x15C)) as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x5C), n.r[14] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x264), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802037A4; return; }
                    cur_pc = 0x802037A4;
                } else {
                    cur_pc = 0x802037D0;
                }
            }
            0x802037D0 => {
                cyc += 11;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x270)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x26C)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x268), n.r[8] as u32);
                let b_taken = n.r[1] == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3A), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x80203808;
                } else {
                    cur_pc = 0x802037FC;
                }
            }
            0x802037FC => {
                cyc += 3;
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x25C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x80203810;
                } else {
                    cur_pc = 0x80203808;
                }
            }
            0x80203808 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x25C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203834; return;
                } else {
                    cur_pc = 0x80203810;
                }
            }
            0x80203810 => {
                cyc += 9;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3B), n.r[25] as u8);
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x64)) as u64;
                n.r[9] = n.r[25] & 0xFFu64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802036B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80203834; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203834(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203834 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80203850;
                } else {
                    cur_pc = 0x80203840;
                }
            }
            0x80203840 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x80203858;
                } else {
                    cur_pc = 0x80203850;
                }
            }
            0x80203850 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x80203858;
                }
            }
            0x80203858 => {
                cyc += 15;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x5C), n.r[13] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x5D), n.r[25] as u8);
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x3A)) as u64;
                n.r[31] = 0xFFFFFFFF80203894u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x80203894 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x260), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802038AC;
                } else {
                    cur_pc = 0x802038A4;
                }
            }
            0x802038A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    cur_pc = 0x802038AC;
                }
            }
            0x802038AC => {
                cyc += 9;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x27E)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x280)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x46), 0u64 as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x264), 0u32);
                n.w16((n.r[29] as u32).wrapping_add(0x42), n.r[11] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802038CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802038cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802038CC => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x284)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[15] as u32) as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x4C), n.r[24] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x284)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (16i64) { 1 } else { 0 };
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x264), n.r[11] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x284), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802038CC; return; }
                    cur_pc = 0x802038CC;
                } else {
                    cur_pc = 0x80203900;
                }
            }
            0x80203900 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x264), 0u32);
                cur_pc = 0x80203904;
            }
            0x80203904 => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x288)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[14] as u32) as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x48), n.r[13] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x288)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (4i64) { 1 } else { 0 };
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x264), n.r[10] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x288), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80203904; return; }
                    cur_pc = 0x80203904;
                } else {
                    cur_pc = 0x80203938;
                }
            }
            0x80203938 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x290)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80203960u64;
                n.r[6] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x80203960 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x260), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203978; return;
                } else {
                    cur_pc = 0x80203970;
                }
            }
            0x80203970 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203984; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80203978; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203978(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203978 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80203984;
                } else {
                    cur_pc = 0x80203980;
                }
            }
            0x80203980 => {
                cyc += 2;
                n.r[2] = 0x5u64;
                cur_pc = 0x80203984;
            }
            0x80203984 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x278)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80203994 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x63)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[7] as u32);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                if b_taken {
                    cur_pc = 0x802039C4;
                } else {
                    cur_pc = 0x802039B8;
                }
            }
            0x802039B8 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802039D0;
                } else {
                    cur_pc = 0x802039C4;
                }
            }
            0x802039C4 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                cur_pc = 0x802039D0;
            }
            0x802039D0 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203A14; return;
                } else {
                    cur_pc = 0x802039E0;
                }
            }
            0x802039E0 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[11] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[12] as u32) as u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203A14; return;
                } else {
                    cur_pc = 0x80203A00;
                }
            }
            0x80203A00 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802039E0; return; }
                    cur_pc = 0x802039E0;
                } else {
                    n.cycles = cyc; n.pc = 0x80203A14; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203a14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203A14 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0x80u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80203A38;
                } else {
                    cur_pc = 0x80203A24;
                }
            }
            0x80203A24 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203BE8; return;
                } else {
                    cur_pc = 0x80203A38;
                }
            }
            0x80203A38 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                cur_pc = 0x80203A3C;
            }
            0x80203A3C => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x24), 0u64 as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80203A3C; return; }
                    cur_pc = 0x80203A3C;
                } else {
                    cur_pc = 0x80203A5C;
                }
            }
            0x80203A5C => {
                cyc += 15;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[9] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[25] as i64) < (128i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203B64; return;
                } else {
                    cur_pc = 0x80203A98;
                }
            }
            0x80203A98 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203B64; return;
                } else {
                    cur_pc = 0x80203AA0;
                }
            }
            0x80203AA0 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203B30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80203AC0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203ac0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203AC0 => {
                cyc += 16;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x63)) as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, n.r[24] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x1), n.r[25] as u8);
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x63)) as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203B00u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80203BF8; return;
            }
            0x80203B00 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80203B18;
                } else {
                    cur_pc = 0x80203B10;
                }
            }
            0x80203B10 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203BE8; return;
                } else {
                    cur_pc = 0x80203B18;
                }
            }
            0x80203B18 => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                n.r[24] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[9] as u32);
                cur_pc = 0x80203B30;
            }
            0x80203B30 => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[12] as u32);
                n.r[15] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203B64; return;
                } else {
                    cur_pc = 0x80203B54;
                }
            }
            0x80203B54 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203AA0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80203B64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203b64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203B64 => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[1] = 0x80u64;
                n.w32(n.r[24] as u32, n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80203BAC;
                } else {
                    cur_pc = 0x80203B80;
                }
            }
            0x80203B80 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80203BAC;
                } else {
                    cur_pc = 0x80203B98;
                }
            }
            0x80203B98 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80203BE8;
                } else {
                    cur_pc = 0x80203BAC;
                }
            }
            0x80203BAC => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = 0x1u64;
                n.r[24] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[15] as u16);
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x63)) as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203BD8u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80203BF8; return;
            }
            0x80203BD8 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.w32(n.r[13] as u32, 0u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                cur_pc = 0x80203BE8;
            }
            0x80203BE8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203bf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203BF8 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w8((n.r[15] as u32).wrapping_add(0x65), n.r[14] as u8);
                n.r[31] = 0xFFFFFFFF80203C28u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80203C28 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80203C40;
                } else {
                    cur_pc = 0x80203C38;
                }
            }
            0x80203C38 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203CA8; return;
                } else {
                    cur_pc = 0x80203C40;
                }
            }
            0x80203C40 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                cur_pc = 0x80203C44;
            }
            0x80203C44 => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203C6Cu64;
                n.r[6] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x80203C6C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80203C90;
                } else {
                    cur_pc = 0x80203C7C;
                }
            }
            0x80203C7C => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80203C44; return; }
                    cur_pc = 0x80203C44;
                } else {
                    cur_pc = 0x80203C90;
                }
            }
            0x80203C90 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80203CA0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203ca0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203CA0 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                cur_pc = 0x80203CA8;
            }
            0x80203CA8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80203CC0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x164), n.r[5] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x166)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x160), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x168), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[7] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x32), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x80203CF0;
                } else {
                    cur_pc = 0x80203CE4;
                }
            }
            0x80203CE4 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80203CF8;
                } else {
                    cur_pc = 0x80203CF0;
                }
            }
            0x80203CF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    cur_pc = 0x80203CF8;
                }
            }
            0x80203CF8 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[8] = n.r[25] & 0x1u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x80203D14;
                } else {
                    cur_pc = 0x80203D0C;
                }
            }
            0x80203D0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    cur_pc = 0x80203D14;
                }
            }
            0x80203D14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80203D1Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206130; return;
            }
            0x80203D1C => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203D30; return;
                } else {
                    cur_pc = 0x80203D28;
                }
            }
            0x80203D28 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80203D30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203d30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203D30 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80203D64;
                } else {
                    cur_pc = 0x80203D40;
                }
            }
            0x80203D40 => {
                cyc += 3;
                n.w8((n.r[9] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80203D4Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80203D4C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80203D64;
                } else {
                    cur_pc = 0x80203D5C;
                }
            }
            0x80203D5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    cur_pc = 0x80203D64;
                }
            }
            0x80203D64 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x170)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x166)) as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203D88u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80204550; return;
            }
            0x80203D88 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80203DA0;
                } else {
                    cur_pc = 0x80203D98;
                }
            }
            0x80203D98 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    cur_pc = 0x80203DA0;
                }
            }
            0x80203DA0 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x80203DB8;
                } else {
                    cur_pc = 0x80203DB0;
                }
            }
            0x80203DB0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    cur_pc = 0x80203DB8;
                }
            }
            0x80203DB8 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203DD8u64;
                n.r[6] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203dd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203DD8 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80203DF0;
                } else {
                    cur_pc = 0x80203DE8;
                }
            }
            0x80203DE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    cur_pc = 0x80203DF0;
                }
            }
            0x80203DF0 => {
                cyc += 9;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x3A)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[9] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x2E), n.r[11] as u8);
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x64)) as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203EE8; return;
                } else {
                    cur_pc = 0x80203E14;
                }
            }
            0x80203E14 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF80203E28u64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x80203E28 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80203E40;
                } else {
                    cur_pc = 0x80203E38;
                }
            }
            0x80203E38 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    cur_pc = 0x80203E40;
                }
            }
            0x80203E40 => {
                cyc += 11;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203E6Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80203FA0; return;
            }
            0x80203E6C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203E84; return;
                } else {
                    cur_pc = 0x80203E7C;
                }
            }
            0x80203E7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80203E84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203e84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203E84 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80203E98u64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x80203E98 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80203EB0;
                } else {
                    cur_pc = 0x80203EA8;
                }
            }
            0x80203EA8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    cur_pc = 0x80203EB0;
                }
            }
            0x80203EB0 => {
                cyc += 4;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x30)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x80203EE8;
                } else {
                    cur_pc = 0x80203EC0;
                }
            }
            0x80203EC0 => {
                cyc += 10;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x30)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x2E), n.r[12] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[11] as u8);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x64)) as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203E14; return;
                } else {
                    cur_pc = 0x80203EE8;
                }
            }
            0x80203EE8 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x64)) as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80203F08;
                } else {
                    cur_pc = 0x80203F00;
                }
            }
            0x80203F00 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80203F90; return;
                } else {
                    cur_pc = 0x80203F08;
                }
            }
            0x80203F08 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.w16((n.r[29] as u32).wrapping_add(0x38), 0u64 as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x3A), 0u64 as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x3E), 0u64 as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x158), 0u32);
                n.cycles = cyc; n.pc = 0x80203F1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203f1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203F1C => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x44), 0u64 as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x158), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80203F1C; return; }
                    cur_pc = 0x80203F1C;
                } else {
                    cur_pc = 0x80203F3C;
                }
            }
            0x80203F3C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x158), 0u32);
                cur_pc = 0x80203F40;
            }
            0x80203F40 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x40), 0u64 as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x158), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80203F40; return; }
                    cur_pc = 0x80203F40;
                } else {
                    cur_pc = 0x80203F60;
                }
            }
            0x80203F60 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3C), 0u64 as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[24] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80203F88u64;
                n.r[6] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x80203F88 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                cur_pc = 0x80203F90;
            }
            0x80203F90 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80203fa0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80203FA0 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r16(n.r[8] as u32) as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w16(n.r[14] as u32, n.r[1] as u16);
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204010; return;
                } else {
                    cur_pc = 0x80203FE8;
                }
            }
            0x80203FE8 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x24)) as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204000; return;
                } else {
                    cur_pc = 0x80203FF4;
                }
            }
            0x80203FF4 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204034; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80204000; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

