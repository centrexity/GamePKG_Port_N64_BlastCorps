// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802A1074 {
            if v_pc < 0x802A082C {
                if v_pc < 0x802A040C {
                    if v_pc < 0x802A01C4 {
                        if v_pc >= 0x802A0004 && v_pc <= 0x802A0078 { f_802a0004(n); }
                        else                         if v_pc >= 0x802A00AC && v_pc <= 0x802A00D4 { f_802a00ac(n); }
                        else                         if v_pc >= 0x802A0118 && v_pc <= 0x802A0198 { f_802a0118(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A01C4 && v_pc <= 0x802A01E4 { f_802a01c4(n); }
                        else                         if v_pc >= 0x802A0264 && v_pc <= 0x802A0290 { f_802a0264(n); }
                        else                         if v_pc >= 0x802A02E4 && v_pc <= 0x802A0320 { f_802a02e4(n); }
                        else                         if v_pc >= 0x802A0360 && v_pc <= 0x802A03D4 { f_802a0360(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A0608 {
                        if v_pc >= 0x802A040C && v_pc <= 0x802A0480 { f_802a040c(n); }
                        else                         if v_pc >= 0x802A04BC && v_pc <= 0x802A0540 { f_802a04bc(n); }
                        else                         if v_pc >= 0x802A0554 && v_pc <= 0x802A05F8 { f_802a0554(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A0608 && v_pc <= 0x802A0684 { f_802a0608(n); }
                        else                         if v_pc >= 0x802A06B4 && v_pc <= 0x802A06E0 { f_802a06b4(n); }
                        else                         if v_pc >= 0x802A0700 && v_pc <= 0x802A0780 { f_802a0700(n); }
                        else                         if v_pc >= 0x802A0790 && v_pc <= 0x802A080C { f_802a0790(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802A0C54 {
                    if v_pc < 0x802A09D0 {
                        if v_pc >= 0x802A082C && v_pc <= 0x802A08B4 { f_802a082c(n); }
                        else                         if v_pc >= 0x802A08D0 && v_pc <= 0x802A095C { f_802a08d0(n); }
                        else                         if v_pc >= 0x802A0964 && v_pc <= 0x802A09AC { f_802a0964(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A09D0 && v_pc <= 0x802A0A60 { f_802a09d0(n); }
                        else                         if v_pc >= 0x802A0A74 && v_pc <= 0x802A0B00 { f_802a0a74(n); }
                        else                         if v_pc >= 0x802A0B1C && v_pc <= 0x802A0B84 { f_802a0b1c(n); }
                        else                         if v_pc >= 0x802A0BAC && v_pc <= 0x802A0C40 { f_802a0bac(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A0E8C {
                        if v_pc >= 0x802A0C54 && v_pc <= 0x802A0CE4 { f_802a0c54(n); }
                        else                         if v_pc >= 0x802A0CFC && v_pc <= 0x802A0D7C { f_802a0cfc(n); }
                        else                         if v_pc >= 0x802A0D88 && v_pc <= 0x802A0DB0 { f_802a0d88(n); }
                        else                         if v_pc >= 0x802A0E30 && v_pc <= 0x802A0E88 { f_802a0e30(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A0E8C && v_pc <= 0x802A0EF8 { f_802a0e8c(n); }
                        else                         if v_pc >= 0x802A0F0C && v_pc <= 0x802A0F0C { f_802a0f0c(n); }
                        else                         if v_pc >= 0x802A0F78 && v_pc <= 0x802A0FCC { f_802a0f78(n); }
                        else                         if v_pc >= 0x802A0FE0 && v_pc <= 0x802A1060 { f_802a0fe0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802A17FC {
                if v_pc < 0x802A1408 {
                    if v_pc < 0x802A11C4 {
                        if v_pc >= 0x802A1074 && v_pc <= 0x802A1074 { f_802a1074(n); }
                        else                         if v_pc >= 0x802A10E0 && v_pc <= 0x802A1158 { f_802a10e0(n); }
                        else                         if v_pc >= 0x802A1164 && v_pc <= 0x802A1164 { f_802a1164(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A11C4 && v_pc <= 0x802A11C4 { f_802a11c4(n); }
                        else                         if v_pc >= 0x802A1230 && v_pc <= 0x802A12B0 { f_802a1230(n); }
                        else                         if v_pc >= 0x802A12BC && v_pc <= 0x802A1354 { f_802a12bc(n); }
                        else                         if v_pc >= 0x802A1360 && v_pc <= 0x802A1388 { f_802a1360(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A15D8 {
                        if v_pc >= 0x802A1408 && v_pc <= 0x802A1480 { f_802a1408(n); }
                        else                         if v_pc >= 0x802A1494 && v_pc <= 0x802A1520 { f_802a1494(n); }
                        else                         if v_pc >= 0x802A1530 && v_pc <= 0x802A1558 { f_802a1530(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A15D8 && v_pc <= 0x802A166C { f_802a15d8(n); }
                        else                         if v_pc >= 0x802A1674 && v_pc <= 0x802A1708 { f_802a1674(n); }
                        else                         if v_pc >= 0x802A1710 && v_pc <= 0x802A1758 { f_802a1710(n); }
                        else                         if v_pc >= 0x802A1760 && v_pc <= 0x802A17F0 { f_802a1760(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802A1C20 {
                    if v_pc < 0x802A19D0 {
                        if v_pc >= 0x802A17FC && v_pc <= 0x802A1878 { f_802a17fc(n); }
                        else                         if v_pc >= 0x802A188C && v_pc <= 0x802A18E4 { f_802a188c(n); }
                        else                         if v_pc >= 0x802A1934 && v_pc <= 0x802A196C { f_802a1934(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A19D0 && v_pc <= 0x802A1A44 { f_802a19d0(n); }
                        else                         if v_pc >= 0x802A1A4C && v_pc <= 0x802A1AE0 { f_802a1a4c(n); }
                        else                         if v_pc >= 0x802A1AE8 && v_pc <= 0x802A1B68 { f_802a1ae8(n); }
                        else                         if v_pc >= 0x802A1B70 && v_pc <= 0x802A1C00 { f_802a1b70(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A1E24 {
                        if v_pc >= 0x802A1C20 && v_pc <= 0x802A1C78 { f_802a1c20(n); }
                        else                         if v_pc >= 0x802A1C88 && v_pc <= 0x802A1CE0 { f_802a1c88(n); }
                        else                         if v_pc >= 0x802A1CF4 && v_pc <= 0x802A1D7C { f_802a1cf4(n); }
                        else                         if v_pc >= 0x802A1D90 && v_pc <= 0x802A1E10 { f_802a1d90(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A1E24 && v_pc <= 0x802A1EB8 { f_802a1e24(n); }
                        else                         if v_pc >= 0x802A1EC8 && v_pc <= 0x802A1F44 { f_802a1ec8(n); }
                        else                         if v_pc >= 0x802A1F50 && v_pc <= 0x802A1FBC { f_802a1f50(n); }
                        else                         if v_pc >= 0x802A1FC8 && v_pc <= 0x802A1FF8 { f_802a1fc8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802A0004 || nxt > 0x802A1FF8 { return; }
    }
}

pub fn f_802a0004(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0004 => {
                cyc += 28;
                n.r[14] = 0xFFFFFFFF803B0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x7FC0)) as u64;
                n.r[2] = 0x14u64;
                n.r[15] = 0xFFFFFFFF803B0000u64;
                n.multu(n.r[14] as u32, n.r[2] as u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7FC1)) as u64;
                n.r[16] = 0xFFFFFFFF803B0000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x7FC2)) as u64;
                n.r[17] = 0xFFFFFFFF803B0000u64;
                n.r[17] = n.r8((n.r[17] as u32).wrapping_add(0x7FC3)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[22] = 0x9u64;
                n.r[14] = n.lo;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[2] as u32);
                n.r[15] = n.lo;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.multu(n.r[16] as u32, n.r[2] as u32);
                n.r[16] = n.lo;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.multu(n.r[17] as u32, n.r[2] as u32);
                n.r[17] = n.lo;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A0070;
            }
            0x802A0070 => {
                cyc += 2;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A00D4; return;
                } else {
                    cur_pc = 0x802A0078;
                }
            }
            0x802A0078 => {
                cyc += 13;
                n.r[7] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[8] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[9] = n.r16(n.r[16] as u32) as i16 as i64 as u64;
                n.r[10] = n.r16(n.r[17] as u32) as i16 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_mtc1(6, n.r[10] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.r[31] = 0xFFFFFFFF802A00ACu64;
                n.fpu_w(32, 6, 6);
                n.cycles = cyc; n.pc = 0x8029E878; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a00ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A00AC => {
                cyc += 10;
                n.fpu_s(36, 8, 8, 0);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[11] = n.fpu_mfc1(8);
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[23] as u32).wrapping_sub(0x2), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A0070; return;
                } else {
                    cur_pc = 0x802A00D4;
                }
            }
            0x802A00D4 => {
                cyc += 17;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = ((n.r[23] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0118(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0118 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[12]);
                n.r[4] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0x14)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[13] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.r[6] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[13] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 0, 0);
                n.fpu_mtc1(2, n.r[8] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[10] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 30);
                n.fpu_s(2, 2, 2, 30);
                n.fpu_w(32, 4, 4);
                n.fpu_s(36, 0, 0, 0);
                n.fpu_s(2, 4, 4, 30);
                n.r[7] = n.fpu_mfc1(0);
                n.fpu_s(36, 2, 2, 0);
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A0198;
            }
            0x802A0198 => {
                cyc += 11;
                n.w16(n.r[9] as u32, n.r[7] as u16);
                n.fpu_s(36, 4, 4, 0);
                n.r[8] = n.fpu_mfc1(2);
                n.r[10] = n.fpu_mfc1(4);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2), n.r[8] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x4), n.r[10] as u16);
                n.r[4] = n.r16((n.r[13] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A01C4u64;
                n.r[5] = n.r16((n.r[13] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029F6B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a01c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A01C4 => {
                cyc += 4;
                n.w16((n.r[9] as u32).wrapping_add(0x6), n.r[12] as u16);
                n.r[4] = n.r16((n.r[13] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A01D4u64;
                n.r[5] = n.r16((n.r[13] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029F6B0; return;
            }
            0x802A01D4 => {
                cyc += 4;
                n.w16((n.r[9] as u32).wrapping_add(0x8), n.r[12] as u16);
                n.r[4] = n.r16((n.r[13] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A01E4u64;
                n.r[5] = n.r16((n.r[13] as u32).wrapping_add(0x1E)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029F6B0; return;
            }
            0x802A01E4 => {
                cyc += 33;
                n.w16((n.r[9] as u32).wrapping_add(0xA), n.r[12] as u16);
                n.r[4] = n.r16((n.r[13] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[13] as u32).wrapping_add(0x20)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[13] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[13] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[7] as u32);
                n.r[6] = n.r16((n.r[13] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[13] as u32).wrapping_add(0x24)) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 2, 2);
                n.fpu_mtc1(4, n.r[8] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_w(32, 4, 4);
                n.fpu_s(2, 2, 2, 30);
                n.fpu_s(2, 4, 4, 30);
                n.fpu_w(32, 6, 6);
                n.fpu_s(36, 2, 2, 0);
                n.fpu_s(2, 6, 6, 30);
                n.r[7] = n.fpu_mfc1(2);
                n.fpu_s(36, 4, 4, 0);
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0x8), n.r[7] as u16);
                n.fpu_s(36, 6, 6, 0);
                n.r[8] = n.fpu_mfc1(4);
                n.r[10] = n.fpu_mfc1(6);
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_sub(0x6), n.r[8] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0264; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0264(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0264 => {
                cyc += 11;
                n.w16((n.r[9] as u32).wrapping_sub(0x4), n.r[10] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0290 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.r[5] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[5] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[4] = 0x1u64;
                n.w8((n.r[2] as u32).wrapping_add(0x10), n.r[4] as u8);
                n.w16((n.r[2] as u32).wrapping_add(0xE), n.r[3] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0xC), 0u64 as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a02e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A02E4 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.r[4] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[4] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = 0x0u64;
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x10), n.r[4] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0320 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.r[4] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[4] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.fpu_mtc1(0, 0u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x13), 0u64 as u8);
                n.fpu_swc1(0, (n.r[2] as u32).wrapping_add(0x4));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0360(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0360 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.r[5] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[5] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x13), n.r[3] as u8);
                n.fpu_swc1(0, (n.r[2] as u32).wrapping_add(0x4));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A039C => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.r[5] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[5] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x14), n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A03D4 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.r[5] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[5] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x11), n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a040c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A040C => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.r[5] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[5] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x12), n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0444 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.r[5] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[5] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0xC), 0u64 as u16);
                n.w16((n.r[2] as u32).wrapping_add(0xE), n.r[3] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0480 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.r[5] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[5] as i32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_add(0x15), n.r[3] as u8);
                n.fpu_swc1(0, (n.r[2] as u32).wrapping_add(0x8));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a04bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A04BC => {
                cyc += 3;
                n.r[4] = 0x18u64;
                n.mult(n.r[2] as i32, n.r[4] as i32);
                cur_pc = 0x802A04C4;
            }
            0x802A04C4 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x10)) as i8 as i64 as u64;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                n.r[5] = n.r8((n.r[2] as u32).wrapping_add(0x12)) as i8 as i64 as u64;
                n.r[6] = n.r8((n.r[2] as u32).wrapping_add(0x14)) as u64;
                n.r[7] = n.r16((n.r[2] as u32).wrapping_add(0xC)) as u64;
                n.r[8] = n.r16((n.r[2] as u32).wrapping_add(0xE)) as u64;
                n.r[9] = n.r8((n.r[2] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.fpu_lwc1(0, (n.r[2] as u32).wrapping_add(0x4));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0508 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[31] = 0xFFFFFFFF802A051Cu64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.cycles = cyc; n.pc = 0x802A06B4; return;
            }
            0x802A051C => {
                cyc += 9;
                n.r[4] = 0x1u64;
                n.w8((n.r[2] as u32).wrapping_add(0x10), n.r[4] as u8);
                n.w16((n.r[2] as u32).wrapping_add(0xE), n.r[3] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0xC), 0u64 as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0540 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[31] = 0xFFFFFFFF802A0554u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.cycles = cyc; n.pc = 0x802A06B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0554(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0554 => {
                cyc += 7;
                n.r[4] = 0x0u64;
                n.w8((n.r[2] as u32).wrapping_add(0x10), n.r[4] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0570 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[31] = 0xFFFFFFFF802A0584u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.cycles = cyc; n.pc = 0x802A06B4; return;
            }
            0x802A0584 => {
                cyc += 8;
                n.fpu_mtc1(0, 0u32);
                n.w8((n.r[2] as u32).wrapping_add(0x13), 0u64 as u8);
                n.fpu_swc1(0, (n.r[2] as u32).wrapping_add(0x4));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A05A4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802A05B4u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.cycles = cyc; n.pc = 0x802A06B4; return;
            }
            0x802A05B4 => {
                cyc += 7;
                n.w8((n.r[2] as u32).wrapping_add(0x13), n.r[3] as u8);
                n.fpu_swc1(0, (n.r[2] as u32).wrapping_add(0x4));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A05D0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802A05E0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.cycles = cyc; n.pc = 0x802A06B4; return;
            }
            0x802A05E0 => {
                cyc += 6;
                n.w8((n.r[2] as u32).wrapping_add(0x14), n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A05F8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802A0608u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.cycles = cyc; n.pc = 0x802A06B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0608(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0608 => {
                cyc += 6;
                n.w8((n.r[2] as u32).wrapping_add(0x11), n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0620 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802A0630u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.cycles = cyc; n.pc = 0x802A06B4; return;
            }
            0x802A0630 => {
                cyc += 6;
                n.w8((n.r[2] as u32).wrapping_add(0x12), n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0648 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802A0658u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.cycles = cyc; n.pc = 0x802A06B4; return;
            }
            0x802A0658 => {
                cyc += 7;
                n.w16((n.r[2] as u32).wrapping_add(0xC), 0u64 as u16);
                n.w16((n.r[2] as u32).wrapping_add(0xE), n.r[3] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0674 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802A0684u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.cycles = cyc; n.pc = 0x802A06B4; return;
            }
            0x802A0684 => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x10)) as i8 as i64 as u64;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                n.r[5] = n.r8((n.r[2] as u32).wrapping_add(0x12)) as i8 as i64 as u64;
                n.r[6] = n.r8((n.r[2] as u32).wrapping_add(0x14)) as u64;
                n.r[7] = n.r16((n.r[2] as u32).wrapping_add(0xC)) as u64;
                n.r[8] = n.r16((n.r[2] as u32).wrapping_add(0xE)) as u64;
                n.r[9] = n.r8((n.r[2] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.fpu_lwc1(0, (n.r[2] as u32).wrapping_add(0x4));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a06b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A06B4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.r[3] = 0xFFFFFFFF803B0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x35F8)) as i32 as i64 as u64;
                cur_pc = 0x802A06CC;
            }
            0x802A06CC => {
                cyc += 3;
                n.r[4] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                let b_taken = n.r[2] == n.r[4];
                if b_taken {
                    cur_pc = 0x802A06E0;
                } else {
                    cur_pc = 0x802A06D8;
                }
            }
            0x802A06D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A06CC; return; }
                    cur_pc = 0x802A06CC;
                } else {
                    cur_pc = 0x802A06E0;
                }
            }
            0x802A06E0 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[3];
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0700(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0700 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x6778)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                cur_pc = 0x802A0780;
            }
            0x802A0780 => {
                cyc += 4;
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                let b_taken = n.r[8] != 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A082C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A0790; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0790(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0790 => {
                cyc += 13;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8D44)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[10] = 0x8000u64;
                n.r[16] = n.r[9];
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[9] as u32);
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802A07C4u64;
                n.r[5] = 0x8000u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            0x802A07C4 => {
                cyc += 13;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0x0u64;
                n.r[10] = 0x8000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4CE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF802A07F8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x802A07F8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802A080Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802A080C => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8570)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8D40)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6778), n.r[8] as u8);
                n.cycles = cyc; n.pc = 0x802A082C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a082c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A082C => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0xB0));
                cur_pc = 0x802A088C;
            }
            0x802A088C => {
                cyc += 9;
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0xB8));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0xC0));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0xC8));
                n.r[26] = n.r64((n.r[29] as u32).wrapping_add(0xD0));
                n.r[27] = n.r64((n.r[29] as u32).wrapping_add(0xD8));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xE0));
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                cur_pc = 0x802A08AC;
            }
            0x802A08AC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A08B4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.r[16] = n.r[4];
                n.r[31] = 0xFFFFFFFF802A08D0u64;
                n.r[17] = n.r[5];
                n.cycles = cyc; n.pc = 0x802A08E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a08d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A08D0 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A08E4 => {
                cyc += 31;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF60)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[23]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[30]);
                n.r[18] = 0xFFFFFFFF803C0000u64;
                n.r[21] = 0xFFFFFFFF803C0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8D40)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF8D44)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[19] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = 0xFFFFFFFFFF000000u64;
                n.r[23] = 0xFFFFFFFF80000000u64;
                cur_pc = 0x802A095C;
            }
            0x802A095C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A0AA0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A0964; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0964(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0964 => {
                cyc += 7;
                n.r[2] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFDu64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = n.r[2] & n.r[22];
                n.r[2] = ((n.r[2] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A095C; return;
                } else {
                    cur_pc = 0x802A0980;
                }
            }
            0x802A0980 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803C0000u64;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8570)) as i32 as i64 as u64;
                cur_pc = 0x802A098C;
            }
            0x802A098C => {
                cyc += 2;
                let b_taken = n.r[19] == n.r[20];
                if b_taken {
                    cur_pc = 0x802A09A8;
                } else {
                    cur_pc = 0x802A0994;
                }
            }
            0x802A0994 => {
                cyc += 3;
                n.r[3] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                let b_taken = n.r[3] == n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A0A94; return;
                } else {
                    cur_pc = 0x802A09A0;
                }
            }
            0x802A09A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A098C; return; }
                    cur_pc = 0x802A098C;
                } else {
                    cur_pc = 0x802A09A8;
                }
            }
            0x802A09A8 => {
                cyc += 2;
                n.w32(n.r[19] as u32, n.r[2] as u32);
                cur_pc = 0x802A09AC;
            }
            0x802A09AC => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A09D0u64;
                n.r[5] = 0x1000u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a09d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A09D0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = ((n.r[2] as u32) << 3) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.r[8] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4B58)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4CE0)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[9] = n.r16((n.r[2] as u32).wrapping_add(0x6)) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[8] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.w32(n.r[10] as u32, n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[12] = ((n.r[11] as u32).wrapping_sub(n.r[23] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_sub(0x4), n.r[12] as u32);
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[19] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                cur_pc = 0x802A0A50;
            }
            0x802A0A50 => {
                cyc += 4;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[3] as u32);
                n.r[31] = 0xFFFFFFFF802A0A60u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x802A0A60 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802A0A74u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0a74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0A74 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[31] = 0xFFFFFFFF802A0A80u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4B58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A57DC; return;
            }
            0x802A0A80 => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[4] as u32);
                cur_pc = 0x802A0A94;
            }
            0x802A0A94 => {
                cyc += 3;
                n.r[3] = n.r32((n.r[20] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[16] as u32).wrapping_sub(0x4), n.r[3] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A095C; return;
                } else {
                    cur_pc = 0x802A0AA0;
                }
            }
            0x802A0AA0 => {
                cyc += 24;
                n.w32(n.r[18] as u32, n.r[19] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0B00 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[30]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.r[14] = n.r[4];
                n.r[31] = 0xFFFFFFFF802A0B1Cu64;
                n.r[30] = n.r[5];
                n.cycles = cyc; n.pc = 0x802A0B34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0b1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0B1C => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[16];
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0B34 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[28]);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                cur_pc = 0x802A0B84;
            }
            0x802A0B84 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[14]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A0BACu64;
                n.r[5] = 0x1000u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0bac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0BAC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8D44)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as u64;
                n.r[8] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[7] = 0x0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4B58)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4CE0)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[9] = n.r16((n.r[14] as u32).wrapping_add(0x6)) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.r[12] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0xC), n.r[30] as u32);
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                cur_pc = 0x802A0C2C;
            }
            0x802A0C2C => {
                cyc += 5;
                n.r[6] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF802A0C40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x802A0C40 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802A0C54u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0c54(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0C54 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[31] = 0xFFFFFFFF802A0C60u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4B58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A57DC; return;
            }
            0x802A0C60 => {
                cyc += 26;
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[4] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0CC8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[30]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.r[14] = n.r[4];
                n.r[31] = 0xFFFFFFFF802A0CE4u64;
                n.r[30] = n.r[5];
                n.cycles = cyc; n.pc = 0x802A0CFC; return;
            }
            0x802A0CE4 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[16];
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0cfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0CFC => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[28]);
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8D40)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8570)) as i32 as i64 as u64;
                cur_pc = 0x802A0D60;
            }
            0x802A0D60 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[4];
                if b_taken {
                    cur_pc = 0x802A0D7C;
                } else {
                    cur_pc = 0x802A0D68;
                }
            }
            0x802A0D68 => {
                cyc += 3;
                n.r[5] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[5] == n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A0E88; return;
                } else {
                    cur_pc = 0x802A0D74;
                }
            }
            0x802A0D74 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A0D60; return; }
                    cur_pc = 0x802A0D60;
                } else {
                    cur_pc = 0x802A0D7C;
                }
            }
            0x802A0D7C => {
                cyc += 4;
                n.w32(n.r[3] as u32, n.r[14] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802A0D88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0d88(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0D88 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[14]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A0DB0u64;
                n.r[5] = 0x1000u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            0x802A0DB0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8D44)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as u64;
                n.r[8] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[7] = 0x0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4B58)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4CE0)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[9] = n.r16((n.r[14] as u32).wrapping_add(0x6)) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.r[12] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0xC), n.r[30] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[12] as u32);
                n.r[10] = 0xFFFFFFFF80000000u64;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[16] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x802A0E30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0e30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0E30 => {
                cyc += 8;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[16] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF802A0E50u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x802A0E50 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802A0E64u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802A0E64 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[31] = 0xFFFFFFFF802A0E70u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4B58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A57DC; return;
            }
            0x802A0E70 => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[3] as u32, n.r[4] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A0E8C; return;
                } else {
                    cur_pc = 0x802A0E88;
                }
            }
            0x802A0E88 => {
                cyc += 2;
                n.r[16] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0E8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0e8c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0E8C => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A0EE0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[17]);
                n.r[14] = n.r[4];
                n.r[31] = 0xFFFFFFFF802A0EF8u64;
                n.r[17] = n.r[5];
                n.cycles = cyc; n.pc = 0x802A0F0C; return;
            }
            0x802A0EF8 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0f0c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0F0C => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF58)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[28]);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[20] = n.r[14];
                n.r[4] = n.r[17];
                n.r[31] = 0xFFFFFFFF802A0F78u64;
                n.r[5] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0f78(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0F78 => {
                cyc += 21;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8D44)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32) << 3) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[20] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4CE0)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[8] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[3] as u32);
                n.r[31] = 0xFFFFFFFF802A0FCCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x802A0FCC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802A0FE0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a0fe0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A0FE0 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A1040 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[30]);
                n.r[14] = n.r[4];
                n.r[17] = n.r[5];
                n.r[31] = 0xFFFFFFFF802A1060u64;
                n.r[30] = n.r[6];
                n.cycles = cyc; n.pc = 0x802A1074; return;
            }
            0x802A1060 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1074(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1074 => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF58)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[28]);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[20] = n.r[14];
                n.r[4] = n.r[17];
                n.r[31] = 0xFFFFFFFF802A10E0u64;
                n.r[5] = 0x1000u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a10e0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A10E0 => {
                cyc += 30;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8080)) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[5] = 0x14u64;
                n.multu(n.r[5] as u32, n.r[7] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8D44)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[7] as u32);
                n.r[20] = ((n.r[20] as u32) << 3) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[20] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4CE0)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[3] = ((n.r[8] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8D48)) as i32 as i64 as u64;
                n.r[5] = n.lo;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[3] as u32);
                n.r[31] = 0xFFFFFFFF802A1158u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x802A1158 => {
                cyc += 3;
                n.r[18] = n.r16((n.r[20] as u32).wrapping_add(0x4)) as u64;
                n.r[31] = 0xFFFFFFFF802A1164u64;
                n.r[19] = n.r16((n.r[20] as u32).wrapping_add(0x6)) as u64;
                n.cycles = cyc; n.pc = 0x802A5764; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1164(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1164 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a11c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A11C4 => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF58)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[28]);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[20] = n.r[14];
                n.r[4] = n.r[17];
                n.r[31] = 0xFFFFFFFF802A1230u64;
                n.r[5] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1230(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1230 => {
                cyc += 33;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8084)) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8D44)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[7] as u32);
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8080)) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[5] = 0x14u64;
                n.r[20] = ((n.r[20] as u32) << 3) as i32 as i64 as u64;
                n.multu(n.r[5] as u32, n.r[7] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[7] as u32);
                n.r[20] = ((n.r[20] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[20] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4CE0)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[3] = ((n.r[8] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8D48)) as i32 as i64 as u64;
                n.r[5] = n.lo;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[17] as u32);
                cur_pc = 0x802A12B0;
            }
            0x802A12B0 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[3] as u32);
                n.r[31] = 0xFFFFFFFF802A12BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a12bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A12BC => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A1320 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.cop0_r32(12, cyc);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A133C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                cur_pc = 0x802A1354;
            }
            0x802A1354 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[5];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A1354; return; }
                    cur_pc = 0x802A1354;
                } else {
                    n.cycles = cyc; n.pc = 0x802A1360; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1360(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1360 => {
                cyc += 10;
                n.w32((n.r[8] as u32).wrapping_add(0x64), n.r[2] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x68), n.r[3] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x6C), n.r[4] as u32);
                n.r[9] = n.r8((n.r[28] as u32).wrapping_add(0x9B)) as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x70), n.r[9] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A1388 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[14]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[10] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x70), 0u32);
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[3] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x5C), n.r[4] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A1408; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1408(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1408 => {
                cyc += 29;
                n.w32((n.r[9] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x54), n.r[10] as u32);
                n.r[8] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[18] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A1478;
            }
            0x802A1478 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1494; return;
                } else {
                    cur_pc = 0x802A1480;
                }
            }
            0x802A1480 => {
                cyc += 5;
                n.r[14] = n.r64(n.r[8] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[12] as u32).wrapping_sub(0x8), n.r[14]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A1478; return; }
                    cur_pc = 0x802A1478;
                } else {
                    n.cycles = cyc; n.pc = 0x802A1494; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1494(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1494 => {
                cyc += 33;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x34), n.r[10] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x3C), n.r[10] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x40), n.r[10] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x50), n.r[10] as u32);
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A1520;
                } else {
                    cur_pc = 0x802A1518;
                }
            }
            0x802A1518 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1530; return;
                } else {
                    cur_pc = 0x802A1520;
                }
            }
            0x802A1520 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A1530u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A1558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1530(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1530 => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A1558 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.cycles = cyc; n.pc = 0x802A15D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a15d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A15D8 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = n.r[10];
                n.r[5] = n.r[11];
                n.r[31] = 0xFFFFFFFF802A15ECu64;
                n.r[6] = n.r[12];
                n.cycles = cyc; n.pc = 0x80278BF0; return;
            }
            0x802A15EC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x90));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x98));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0xA0));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0xA8));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0xB0));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0xB8));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0xC0));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0xC8));
                n.r[26] = n.r64((n.r[29] as u32).wrapping_add(0xD0));
                n.r[27] = n.r64((n.r[29] as u32).wrapping_add(0xD8));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xE0));
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                cur_pc = 0x802A166C;
            }
            0x802A166C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1674(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1674 => {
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
                cur_pc = 0x802A16A4;
            }
            0x802A16A4 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[8] = n.r[4];
                n.r[31] = 0xFFFFFFFF802A16D0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x190C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802A2D68; return;
            }
            0x802A16D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A16D8u64;
                n.cycles = cyc; n.pc = 0x802A0700; return;
            }
            0x802A16D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A16E0u64;
                n.cycles = cyc; n.pc = 0x802A3008; return;
            }
            0x802A16E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A16E8u64;
                n.cycles = cyc; n.pc = 0x802A1C20; return;
            }
            0x802A16E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A16F0u64;
                n.cycles = cyc; n.pc = 0x802A1C88; return;
            }
            0x802A16F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A16F8u64;
                n.cycles = cyc; n.pc = 0x8029DEA0; return;
            }
            0x802A16F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1700u64;
                n.cycles = cyc; n.pc = 0x802A3D54; return;
            }
            0x802A1700 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1708u64;
                n.cycles = cyc; n.pc = 0x802A3DF8; return;
            }
            0x802A1708 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1710u64;
                n.cycles = cyc; n.pc = 0x802A3E9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1710(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1710 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1718u64;
                n.cycles = cyc; n.pc = 0x802A3F80; return;
            }
            0x802A1718 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1720u64;
                n.cycles = cyc; n.pc = 0x802A4464; return;
            }
            0x802A1720 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1728u64;
                n.cycles = cyc; n.pc = 0x802A1A9C; return;
            }
            0x802A1728 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1730u64;
                n.cycles = cyc; n.pc = 0x802A1934; return;
            }
            0x802A1730 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1738u64;
                n.cycles = cyc; n.pc = 0x8029DC80; return;
            }
            0x802A1738 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1740u64;
                n.cycles = cyc; n.pc = 0x802A4510; return;
            }
            0x802A1740 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1748u64;
                n.cycles = cyc; n.pc = 0x802A2C54; return;
            }
            0x802A1748 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1750u64;
                n.cycles = cyc; n.pc = 0x802A5F30; return;
            }
            0x802A1750 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1758u64;
                n.cycles = cyc; n.pc = 0x802BC840; return;
            }
            0x802A1758 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1760u64;
                n.cycles = cyc; n.pc = 0x802A1D54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1760(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1760 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1768u64;
                n.cycles = cyc; n.pc = 0x802C049C; return;
            }
            0x802A1768 => {
                cyc += 4;
                n.r[16] = n.r[8];
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[16] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                cur_pc = 0x802A1774;
            }
            0x802A1774 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A1784u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028FDA0; return;
            }
            0x802A1784 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r64((n.r[4] as u32).wrapping_add(0x4A98));
                n.r[1] = 0x80u64;
                n.r[8] = n.r[16];
                let b_taken = n.r[4] == n.r[1];
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A17A4;
                } else {
                    cur_pc = 0x802A179C;
                }
            }
            0x802A179C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A17A4u64;
                n.cycles = cyc; n.pc = 0x802A350C; return;
            }
            0x802A17A4 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AC1), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DB), 0u64 as u8);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r64((n.r[4] as u32).wrapping_add(0x4A98));
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DC), 0u64 as u8);
                n.r[1] = 0x2u64;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A17F0;
                } else {
                    cur_pc = 0x802A17D0;
                }
            }
            0x802A17D0 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1824; return;
                } else {
                    cur_pc = 0x802A17E0;
                }
            }
            0x802A17E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A17E8u64;
                n.cycles = cyc; n.pc = 0x802A303C; return;
            }
            0x802A17E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1824; return;
                } else {
                    cur_pc = 0x802A17F0;
                }
            }
            0x802A17F0 => {
                cyc += 3;
                n.r[1] = 0x80u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A181C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A17FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a17fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A17FC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x190C)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802A181C;
                } else {
                    cur_pc = 0x802A180C;
                }
            }
            0x802A180C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1814u64;
                n.cycles = cyc; n.pc = 0x802A303C; return;
            }
            0x802A1814 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A181Cu64;
                n.cycles = cyc; n.pc = 0x802A30DC; return;
            }
            0x802A181C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1824u64;
                n.cycles = cyc; n.pc = 0x802A3134; return;
            }
            0x802A1824 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A182Cu64;
                n.cycles = cyc; n.pc = 0x802A3198; return;
            }
            0x802A182C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1834u64;
                n.cycles = cyc; n.pc = 0x802CEAA0; return;
            }
            0x802A1834 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A183Cu64;
                n.cycles = cyc; n.pc = 0x802A19F4; return;
            }
            0x802A183C => {
                cyc += 8;
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[16] = n.r[8];
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1904), n.r[4] as u32);
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                cur_pc = 0x802A1858;
            }
            0x802A1858 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1900), n.r[4] as u32);
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A1878u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026FBB0; return;
            }
            0x802A1878 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[16] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A188Cu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028D4C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a188c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A188C => {
                cyc += 5;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A18A0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028C190; return;
            }
            0x802A18A0 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r64((n.r[4] as u32).wrapping_add(0x4A98));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC50), 0u64 as u8);
                n.r[1] = 0x2u64;
                let b_taken = n.r[4] == n.r[1];
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A18E4;
                } else {
                    cur_pc = 0x802A18BC;
                }
            }
            0x802A18BC => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = n.r64((n.r[1] as u32).wrapping_sub(0x2780));
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A18E4;
                } else {
                    cur_pc = 0x802A18CC;
                }
            }
            0x802A18CC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x190C)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802A18E4;
                } else {
                    cur_pc = 0x802A18DC;
                }
            }
            0x802A18DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A18E4u64;
                n.cycles = cyc; n.pc = 0x802C4BF0; return;
            }
            0x802A18E4 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1934(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1934 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF80300000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x6480)) as i32 as i64 as u64;
                cur_pc = 0x802A195C;
            }
            0x802A195C => {
                cyc += 4;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x15)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A19D0; return;
                } else {
                    cur_pc = 0x802A196C;
                }
            }
            0x802A196C => {
                cyc += 25;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[2] as u32).wrapping_add(0x14)) as u64;
                n.r[5] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as i32) >> 5) as i64 as u64;
                n.r[7] = ((n.r[3] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x16), n.r[7] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x22), n.r[7] as u16);
                n.r[5] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[7] = ((n.r[5] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x1A), n.r[7] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x20), n.r[7] as u16);
                n.r[7] = ((n.r[3] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x1C), n.r[7] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x28), n.r[7] as u16);
                n.r[7] = ((n.r[5] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x18), n.r[4] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x1E), n.r[4] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x24), n.r[4] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x2A), n.r[4] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x26), n.r[7] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x2C), n.r[7] as u16);
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A195C; return; }
                    cur_pc = 0x802A195C;
                } else {
                    n.cycles = cyc; n.pc = 0x802A19D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a19d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A19D0 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A19F4 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x3549)) as u64;
                cur_pc = 0x802A19FC;
            }
            0x802A19FC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1A88; return;
                } else {
                    cur_pc = 0x802A1A0C;
                }
            }
            0x802A1A0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1A14u64;
                n.r[11] = 0x98u64;
                n.cycles = cyc; n.pc = 0x802A396C; return;
            }
            0x802A1A14 => {
                cyc += 13;
                n.r[2] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3540), n.r[2] as u32);
                n.r[3] = n.r32((n.r[18] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[6] = 0xFFFFFFFF803A0000u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x3550)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x354E)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[6] as u32).wrapping_sub(0x354C)) as i16 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A1A44;
            }
            0x802A1A44 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1A78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A1A4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1a4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1A4C => {
                cyc += 11;
                n.r[7] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x10), n.r[7] as u16);
                n.r[7] = n.r16((n.r[2] as u32).wrapping_sub(0xE)) as i16 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0xE), n.r[7] as u16);
                n.r[7] = n.r16((n.r[2] as u32).wrapping_sub(0xC)) as i16 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[2] as u32).wrapping_sub(0xC), n.r[7] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1A44; return;
                } else {
                    cur_pc = 0x802A1A78;
                }
            }
            0x802A1A78 => {
                cyc += 5;
                n.r[2] = n.r32((n.r[18] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3544), n.r[2] as u32);
                cur_pc = 0x802A1A88;
            }
            0x802A1A88 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A1A9C => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7820)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7824)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[15] = 0x1u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A1AE0;
            }
            0x802A1AE0 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1B40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A1AE8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1ae8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1AE8 => {
                cyc += 22;
                n.w16(n.r[11] as u32, n.r[15] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x2), 0u64 as u16);
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.w16((n.r[11] as u32).wrapping_add(0x8), 0u64 as u16);
                n.w16((n.r[11] as u32).wrapping_add(0xA), n.r[15] as u16);
                n.w32((n.r[11] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x10), 0u32);
                n.w16((n.r[11] as u32).wrapping_add(0x14), n.r[15] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x16), 0u64 as u16);
                n.w32((n.r[11] as u32).wrapping_add(0x18), 0u32);
                n.w16((n.r[11] as u32).wrapping_add(0x1C), 0u64 as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x1E), n.r[15] as u16);
                n.w32((n.r[11] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x3C), 0u32);
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1AE0; return;
                } else {
                    cur_pc = 0x802A1B40;
                }
            }
            0x802A1B40 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7828)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                n.w32(n.r[13] as u32, n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1C00; return;
                } else {
                    cur_pc = 0x802A1B50;
                }
            }
            0x802A1B50 => {
                cyc += 3;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[18] = n.r[14];
                cur_pc = 0x802A1B58;
            }
            0x802A1B58 => {
                cyc += 5;
                n.r[15] = n.r[18];
                n.r[16] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[17] = n.r32((n.r[15] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[18] = ((n.r[15] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                cur_pc = 0x802A1B68;
            }
            0x802A1B68 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1BF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A1B70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1b70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1B70 => {
                cyc += 33;
                n.r[19] = n.r16(n.r[18] as u32) as i16 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_sub(0x28), n.r[19] as u32);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_sub(0x24), n.r[19] as u32);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_sub(0x40)) as i16 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_sub(0x20), n.r[19] as u32);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_sub(0x3E)) as i16 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_sub(0x1C), n.r[19] as u32);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_sub(0x3C)) as i16 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_sub(0x18), n.r[19] as u32);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_sub(0x3A)) as i16 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_sub(0x14), n.r[19] as u32);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_sub(0x38)) as i16 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_sub(0x10), n.r[19] as u32);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_sub(0x36)) as i16 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_sub(0xC), n.r[19] as u32);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_sub(0x34)) as i16 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_sub(0x8), n.r[19] as u32);
                n.r[19] = n.r8((n.r[18] as u32).wrapping_sub(0x32)) as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[11] as u32).wrapping_sub(0x4), n.r[19] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1B68; return;
                } else {
                    cur_pc = 0x802A1BF4;
                }
            }
            0x802A1BF4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1B58; return;
                } else {
                    cur_pc = 0x802A1C00;
                }
            }
            0x802A1C00 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x782C)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1c20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1C20 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A1C38;
            }
            0x802A1C38 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    cur_pc = 0x802A1C78;
                } else {
                    cur_pc = 0x802A1C40;
                }
            }
            0x802A1C40 => {
                cyc += 5;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[17] = 0xFFFFFFFF80000000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x802A1C50;
            }
            0x802A1C50 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802A1C70;
                } else {
                    cur_pc = 0x802A1C58;
                }
            }
            0x802A1C58 => {
                cyc += 3;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A1C64u64;
                n.r[14] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CFC; return;
            }
            0x802A1C64 => {
                cyc += 3;
                n.w32(n.r[12] as u32, n.r[16] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A1C50; return; }
                    cur_pc = 0x802A1C50;
                } else {
                    cur_pc = 0x802A1C70;
                }
            }
            0x802A1C70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[12];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A1C38; return; }
                    cur_pc = 0x802A1C38;
                } else {
                    cur_pc = 0x802A1C78;
                }
            }
            0x802A1C78 => {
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

pub fn f_802a1c88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1C88 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[13]);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = 0x6u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A1CC8;
            }
            0x802A1CC8 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1CF4; return;
                } else {
                    cur_pc = 0x802A1CD0;
                }
            }
            0x802A1CD0 => {
                cyc += 4;
                n.r[12] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[13];
                if b_taken {
                    n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A1CC8; return; }
                    cur_pc = 0x802A1CC8;
                } else {
                    cur_pc = 0x802A1CE0;
                }
            }
            0x802A1CE0 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_sub(0x4), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A1CC8; return; }
                    cur_pc = 0x802A1CC8;
                } else {
                    n.cycles = cyc; n.pc = 0x802A1CF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1cf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1CF4 => {
                cyc += 24;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1920), n.r[9] as u32);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x191C), n.r[9] as u32);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1918), n.r[9] as u32);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1914), n.r[9] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A1D54 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF802A1D68u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x146D), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A1EC8; return;
            }
            0x802A1D68 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFED0)) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                cur_pc = 0x802A1D74;
            }
            0x802A1D74 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1D90; return;
                } else {
                    cur_pc = 0x802A1D7C;
                }
            }
            0x802A1D7C => {
                cyc += 5;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0xA2A), 0u64 as u8);
                n.w8((n.r[9] as u32).wrapping_add(0xA2B), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xA30)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A1D74; return; }
                    cur_pc = 0x802A1D74;
                } else {
                    n.cycles = cyc; n.pc = 0x802A1D90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1d90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1D90 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x900)) as i32 as i64 as u64;
                n.r[10] = 0x4u64;
                cur_pc = 0x802A1D9C;
            }
            0x802A1D9C => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802A1DB8;
                } else {
                    cur_pc = 0x802A1DA4;
                }
            }
            0x802A1DA4 => {
                cyc += 5;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x4B0), 0u64 as u16);
                n.w8((n.r[9] as u32).wrapping_add(0x4B2), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4B8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A1D9C; return; }
                    cur_pc = 0x802A1D9C;
                } else {
                    cur_pc = 0x802A1DB8;
                }
            }
            0x802A1DB8 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1BE0)) as i32 as i64 as u64;
                n.r[10] = 0x2u64;
                cur_pc = 0x802A1DC4;
            }
            0x802A1DC4 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802A1DE0;
                } else {
                    cur_pc = 0x802A1DCC;
                }
            }
            0x802A1DCC => {
                cyc += 5;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x470), 0u64 as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x472), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x478)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A1DC4; return; }
                    cur_pc = 0x802A1DC4;
                } else {
                    cur_pc = 0x802A1DE0;
                }
            }
            0x802A1DE0 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A1DF8u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802A2BB0; return;
            }
            0x802A1DF8 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A1E08;
            }
            0x802A1E08 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1EB8; return;
                } else {
                    cur_pc = 0x802A1E10;
                }
            }
            0x802A1E10 => {
                cyc += 5;
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x6)) as u64;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x7)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A1E24u64;
                n.r[11] = n.r[11] | n.r[1];
                n.cycles = cyc; n.pc = 0x802A2A98; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1e24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1E24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1E2Cu64;
                n.cycles = cyc; n.pc = 0x802A2164; return;
            }
            0x802A1E2C => {
                cyc += 6;
                n.r[12] = n.r[16];
                n.r[16] = n.r32((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A1E44u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A08E4; return;
            }
            0x802A1E44 => {
                cyc += 15;
                n.r[13] = n.r16((n.r[9] as u32).wrapping_add(0xA)) as u64;
                n.w16((n.r[12] as u32).wrapping_add(0xE), n.r[13] as u16);
                n.r[1] = n.r8(n.r[9] as u32) as u64;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.r[14] = n.r8((n.r[9] as u32).wrapping_add(0x3)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = n.r[13] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x5)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r[14] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A1E80u64;
                n.r[15] = n.r[15] | n.r[1];
                n.cycles = cyc; n.pc = 0x802A26A8; return;
            }
            0x802A1E80 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A1E88u64;
                n.r[16] = n.r8((n.r[9] as u32).wrapping_add(0x8)) as u64;
                n.cycles = cyc; n.pc = 0x802A20F4; return;
            }
            0x802A1E88 => {
                cyc += 10;
                n.r[16] = n.r8((n.r[9] as u32).wrapping_add(0x9)) as u64;
                n.r[17] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[12] as u32).wrapping_add(0x6), n.r[16] as u8);
                n.r[17] = n.r8((n.r[17] as u32).wrapping_sub(0x146D)) as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x146D), n.r[17] as u8);
                n.r[16] = n.r8((n.r[9] as u32).wrapping_add(0x8)) as u64;
                n.r[31] = 0xFFFFFFFF802A1EB0u64;
                n.r[25] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as u64;
                n.cycles = cyc; n.pc = 0x802A21AC; return;
            }
            0x802A1EB0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xE)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1E08; return;
                } else {
                    cur_pc = 0x802A1EB8;
                }
            }
            0x802A1EB8 => {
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

pub fn f_802a1ec8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1EC8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[10]);
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802A1EF0;
                } else {
                    cur_pc = 0x802A1EE4;
                }
            }
            0x802A1EE4 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x30D0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A1EF0;
                }
            }
            0x802A1EF0 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A1F08;
                } else {
                    cur_pc = 0x802A1EFC;
                }
            }
            0x802A1EFC => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3194)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A1F08;
                }
            }
            0x802A1F08 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A1F20;
                } else {
                    cur_pc = 0x802A1F14;
                }
            }
            0x802A1F14 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x32A0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A1F20;
                }
            }
            0x802A1F20 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A1F38;
                } else {
                    cur_pc = 0x802A1F2C;
                }
            }
            0x802A1F2C => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x331C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A1F38;
                }
            }
            0x802A1F38 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1F50; return;
                } else {
                    cur_pc = 0x802A1F44;
                }
            }
            0x802A1F44 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x33C8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A1F50; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1f50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1F50 => {
                cyc += 3;
                n.r[1] = 0x5u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A1F68;
                } else {
                    cur_pc = 0x802A1F5C;
                }
            }
            0x802A1F5C => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3444)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A1F68;
                }
            }
            0x802A1F68 => {
                cyc += 3;
                n.r[1] = 0x9u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A1F80;
                } else {
                    cur_pc = 0x802A1F74;
                }
            }
            0x802A1F74 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3538)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A1F80;
                }
            }
            0x802A1F80 => {
                cyc += 3;
                n.r[1] = 0xAu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A1F98;
                } else {
                    cur_pc = 0x802A1F8C;
                }
            }
            0x802A1F8C => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3614)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A1F98;
                }
            }
            0x802A1F98 => {
                cyc += 3;
                n.r[1] = 0xCu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A1FB0;
                } else {
                    cur_pc = 0x802A1FA4;
                }
            }
            0x802A1FA4 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x36C0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A1FB0;
                }
            }
            0x802A1FB0 => {
                cyc += 3;
                n.r[1] = 0xDu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A1FC8; return;
                } else {
                    cur_pc = 0x802A1FBC;
                }
            }
            0x802A1FBC => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3784)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A1FC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a1fc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A1FC8 => {
                cyc += 3;
                n.r[1] = 0xEu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A1FE0;
                } else {
                    cur_pc = 0x802A1FD4;
                }
            }
            0x802A1FD4 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3890)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A1FE0;
                }
            }
            0x802A1FE0 => {
                cyc += 3;
                n.r[1] = 0xFu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A1FF8;
                } else {
                    cur_pc = 0x802A1FEC;
                }
            }
            0x802A1FEC => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x393C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A1FF8;
                }
            }
            0x802A1FF8 => {
                cyc += 3;
                n.r[1] = 0x10u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A2010; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A2004; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

