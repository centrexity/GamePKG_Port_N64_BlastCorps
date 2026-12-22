// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802C5010 {
            if v_pc < 0x802C4724 {
                if v_pc < 0x802C4390 {
                    if v_pc < 0x802C416C {
                        if v_pc >= 0x802C4000 && v_pc <= 0x802C407C { f_802c4000(n); }
                        else                         if v_pc >= 0x802C4080 && v_pc <= 0x802C40BC { f_802c4080(n); }
                        else                         if v_pc >= 0x802C4108 && v_pc <= 0x802C414C { f_802c4108(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C416C && v_pc <= 0x802C41FC { f_802c416c(n); }
                        else                         if v_pc >= 0x802C4204 && v_pc <= 0x802C4268 { f_802c4204(n); }
                        else                         if v_pc >= 0x802C4270 && v_pc <= 0x802C42EC { f_802c4270(n); }
                        else                         if v_pc >= 0x802C42F0 && v_pc <= 0x802C4310 { f_802c42f0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C44F4 {
                        if v_pc >= 0x802C4390 && v_pc <= 0x802C43BC { f_802c4390(n); }
                        else                         if v_pc >= 0x802C43C4 && v_pc <= 0x802C4444 { f_802c43c4(n); }
                        else                         if v_pc >= 0x802C444C && v_pc <= 0x802C44E4 { f_802c444c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C44F4 && v_pc <= 0x802C457C { f_802c44f4(n); }
                        else                         if v_pc >= 0x802C4584 && v_pc <= 0x802C4624 { f_802c4584(n); }
                        else                         if v_pc >= 0x802C4628 && v_pc <= 0x802C467C { f_802c4628(n); }
                        else                         if v_pc >= 0x802C469C && v_pc <= 0x802C471C { f_802c469c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802C4C84 {
                    if v_pc < 0x802C4A40 {
                        if v_pc >= 0x802C4724 && v_pc <= 0x802C4724 { f_802c4724(n); }
                        else                         if v_pc >= 0x802C47A4 && v_pc <= 0x802C480C { f_802c47a4(n); }
                        else                         if v_pc >= 0x802C4814 && v_pc <= 0x802C4894 { f_802c4814(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C4A40 && v_pc <= 0x802C4AC4 { f_802c4a40(n); }
                        else                         if v_pc >= 0x802C4AD8 && v_pc <= 0x802C4B2C { f_802c4ad8(n); }
                        else                         if v_pc >= 0x802C4B54 && v_pc <= 0x802C4BBC { f_802c4b54(n); }
                        else                         if v_pc >= 0x802C4BF0 && v_pc <= 0x802C4C74 { f_802c4bf0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C4E04 {
                        if v_pc >= 0x802C4C84 && v_pc <= 0x802C4CF4 { f_802c4c84(n); }
                        else                         if v_pc >= 0x802C4D0C && v_pc <= 0x802C4D6C { f_802c4d0c(n); }
                        else                         if v_pc >= 0x802C4D84 && v_pc <= 0x802C4DE4 { f_802c4d84(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C4E04 && v_pc <= 0x802C4E58 { f_802c4e04(n); }
                        else                         if v_pc >= 0x802C4EA4 && v_pc <= 0x802C4F04 { f_802c4ea4(n); }
                        else                         if v_pc >= 0x802C4F0C && v_pc <= 0x802C4F88 { f_802c4f0c(n); }
                        else                         if v_pc >= 0x802C4F9C && v_pc <= 0x802C5008 { f_802c4f9c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802C583C {
                if v_pc < 0x802C53B0 {
                    if v_pc < 0x802C51AC {
                        if v_pc >= 0x802C5010 && v_pc <= 0x802C50A4 { f_802c5010(n); }
                        else                         if v_pc >= 0x802C50A8 && v_pc <= 0x802C50EC { f_802c50a8(n); }
                        else                         if v_pc >= 0x802C5120 && v_pc <= 0x802C51A0 { f_802c5120(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C51AC && v_pc <= 0x802C522C { f_802c51ac(n); }
                        else                         if v_pc >= 0x802C5240 && v_pc <= 0x802C52D0 { f_802c5240(n); }
                        else                         if v_pc >= 0x802C52E4 && v_pc <= 0x802C531C { f_802c52e4(n); }
                        else                         if v_pc >= 0x802C5330 && v_pc <= 0x802C5330 { f_802c5330(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C5590 {
                        if v_pc >= 0x802C53B0 && v_pc <= 0x802C5434 { f_802c53b0(n); }
                        else                         if v_pc >= 0x802C544C && v_pc <= 0x802C54A8 { f_802c544c(n); }
                        else                         if v_pc >= 0x802C54DC && v_pc <= 0x802C5580 { f_802c54dc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C5590 && v_pc <= 0x802C5628 { f_802c5590(n); }
                        else                         if v_pc >= 0x802C5640 && v_pc <= 0x802C56DC { f_802c5640(n); }
                        else                         if v_pc >= 0x802C56E4 && v_pc <= 0x802C5780 { f_802c56e4(n); }
                        else                         if v_pc >= 0x802C5794 && v_pc <= 0x802C5828 { f_802c5794(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802C5C64 {
                    if v_pc < 0x802C5A14 {
                        if v_pc >= 0x802C583C && v_pc <= 0x802C5890 { f_802c583c(n); }
                        else                         if v_pc >= 0x802C58E0 && v_pc <= 0x802C5920 { f_802c58e0(n); }
                        else                         if v_pc >= 0x802C5970 && v_pc <= 0x802C59F0 { f_802c5970(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C5A14 && v_pc <= 0x802C5AAC { f_802c5a14(n); }
                        else                         if v_pc >= 0x802C5AB4 && v_pc <= 0x802C5B58 { f_802c5ab4(n); }
                        else                         if v_pc >= 0x802C5B60 && v_pc <= 0x802C5BD4 { f_802c5b60(n); }
                        else                         if v_pc >= 0x802C5BDC && v_pc <= 0x802C5C54 { f_802c5bdc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C5E30 {
                        if v_pc >= 0x802C5C64 && v_pc <= 0x802C5CB8 { f_802c5c64(n); }
                        else                         if v_pc >= 0x802C5CCC && v_pc <= 0x802C5D78 { f_802c5ccc(n); }
                        else                         if v_pc >= 0x802C5D80 && v_pc <= 0x802C5E28 { f_802c5d80(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C5E30 && v_pc <= 0x802C5E94 { f_802c5e30(n); }
                        else                         if v_pc >= 0x802C5EB4 && v_pc <= 0x802C5F24 { f_802c5eb4(n); }
                        else                         if v_pc >= 0x802C5F34 && v_pc <= 0x802C5F98 { f_802c5f34(n); }
                        else                         if v_pc >= 0x802C5FA8 && v_pc <= 0x802C5FFC { f_802c5fa8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802C4000 || nxt > 0x802C5FFC { return; }
    }
}

pub fn f_802c4000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4000 => {
                cyc += 29;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x24E8)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x26D8)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x2744)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x28E4)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x2954)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x2984)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x29D0)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x2A5C)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x2A80)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x2C70)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x2E60)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3050)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3240)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3430)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3620)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x37C0)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x37E4)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3804)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x382C)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3848)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x386C)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3888)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x399C)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3B44)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3C14)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3DD4)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x3EB4)) as i8 as i64 as u64;
                cur_pc = 0x802C4070;
            }
            0x802C4070 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                cur_pc = 0x802C407C;
            }
            0x802C407C => {
                cyc += 2;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.cycles = cyc; n.pc = 0x802C4080; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4080(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4080 => {
                cyc += 9;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                cur_pc = 0x802C40A0;
            }
            0x802C40A0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C40BCu64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C41C0; return;
            }
            0x802C40BC => {
                cyc += 19;
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = n.r64(n.r[29] as u32);
                n.w32(n.r[14] as u32, n.r[4] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[5] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4108(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4108 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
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
                n.w32((n.r[1] as u32).wrapping_add(0x7830), n.r[4] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7834), n.r[5] as u32);
                cur_pc = 0x802C414C;
            }
            0x802C414C => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7830)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7834)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C416Cu64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[6]);
                n.cycles = cyc; n.pc = 0x8025C230; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c416c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C416C => {
                cyc += 21;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7830)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7834)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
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
            0x802C41C0 => {
                cyc += 5;
                n.r[21] = 0x1u64;
                n.r[14] = 0xFu64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[16] = ((n.r[21] as u32) << (n.r[7] as u32 & 31)) as i32 as i64 as u64;
                cur_pc = 0x802C41D0;
            }
            0x802C41D0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[20] = 0x80u64;
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[22] = 0x2u64;
                n.r[11] = 0u64;
                n.r[12] = n.r[20];
                n.r[9] = n.r[21];
                n.r[14] = ((n.r[21] as u32) << (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[21] as u32) << (n.r[7] as u32 & 31)) as i32 as i64 as u64;
                cur_pc = 0x802C41FC;
            }
            0x802C41FC => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[20];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C420C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C4204; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4204(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4204 => {
                cyc += 3;
                n.r[11] = n.r8(n.r[4] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C420C;
            }
            0x802C420C => {
                cyc += 4;
                n.r[23] = n.r[11] & n.r[12];
                n.r[12] = ((n.r[12] as u32) >> (n.r[21] as u32 & 31)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802C4220;
                } else {
                    cur_pc = 0x802C421C;
                }
            }
            0x802C421C => {
                cyc += 2;
                n.r[12] = n.r[20];
                cur_pc = 0x802C4220;
            }
            0x802C4220 => {
                cyc += 2;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802C424C;
                } else {
                    cur_pc = 0x802C4228;
                }
            }
            0x802C4228 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C4230u64;
                n.r[7] = n.r[20];
                n.cycles = cyc; n.pc = 0x802C42CC; return;
            }
            0x802C4230 => {
                cyc += 7;
                n.r[23] = ((n.r[6] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8(n.r[5] as u32, n.r[2] as u8);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.w8(n.r[23] as u32, n.r[2] as u8);
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[9] & n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C41FC; return;
                } else {
                    cur_pc = 0x802C424C;
                }
            }
            0x802C424C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C4254u64;
                n.r[7] = n.r[13];
                n.cycles = cyc; n.pc = 0x802C42CC; return;
            }
            0x802C4254 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C42AC; return;
                } else {
                    cur_pc = 0x802C425C;
                }
            }
            0x802C425C => {
                cyc += 3;
                n.r[8] = n.r[2];
                n.r[31] = 0xFFFFFFFF802C4268u64;
                n.r[7] = n.r[14];
                n.cycles = cyc; n.pc = 0x802C42CC; return;
            }
            0x802C4268 => {
                cyc += 3;
                n.r[25] = ((n.r[2] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[23] = 0u64;
                n.cycles = cyc; n.pc = 0x802C4270; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4270(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4270 => {
                cyc += 13;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r[24] & n.r[16];
                n.r[24] = ((n.r[6] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[24] as u32) as u64;
                n.r[10] = ((n.r[6] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[23] as i64) { 1 } else { 0 };
                n.w8(n.r[5] as u32, n.r[24] as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r[9] & n.r[16];
                let b_taken = n.r[1] == 0u64;
                n.w8(n.r[10] as u32, n.r[24] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C4270; return; }
                    cur_pc = 0x802C4270;
                } else {
                    cur_pc = 0x802C42A4;
                }
            }
            0x802C42A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C41FC; return;
                } else {
                    cur_pc = 0x802C42AC;
                }
            }
            0x802C42AC => {
                cyc += 3;
                n.r[23] = n.r[4] & n.r[21];
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802C42BC;
                } else {
                    cur_pc = 0x802C42B8;
                }
            }
            0x802C42B8 => {
                cyc += 2;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C42BC;
            }
            0x802C42BC => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C42CC => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802C42D0;
            }
            0x802C42D0 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[20];
                if b_taken {
                    cur_pc = 0x802C42E0;
                } else {
                    cur_pc = 0x802C42D8;
                }
            }
            0x802C42D8 => {
                cyc += 3;
                n.r[11] = n.r8(n.r[4] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C42E0;
            }
            0x802C42E0 => {
                cyc += 3;
                n.r[23] = n.r[11] & n.r[12];
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C42F0; return;
                } else {
                    cur_pc = 0x802C42EC;
                }
            }
            0x802C42EC => {
                cyc += 2;
                n.r[2] = n.r[2] | n.r[7];
                n.cycles = cyc; n.pc = 0x802C42F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c42f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C42F0 => {
                cyc += 3;
                n.r[12] = ((n.r[12] as u32) >> 1) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[7] = ((n.r[7] as u32) >> 1) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C4300;
                } else {
                    cur_pc = 0x802C42FC;
                }
            }
            0x802C42FC => {
                cyc += 2;
                n.r[12] = n.r[20];
                cur_pc = 0x802C4300;
            }
            0x802C4300 => {
                cyc += 2;
                let b_taken = n.r[7] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C42D0; return;
                } else {
                    cur_pc = 0x802C4308;
                }
            }
            0x802C4308 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C4310 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.r[4] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7840), n.r[4] as u16);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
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
                n.cycles = cyc; n.pc = 0x802C4390; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4390(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4390 => {
                cyc += 11;
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x784C), 0u64 as u16);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C43BCu64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7844)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802C43BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C43C4u64;
                n.r[21] = 0u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c43c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C43C4 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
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
                cur_pc = 0x802C4444;
            }
            0x802C4444 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c444c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C444C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7844)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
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
                cur_pc = 0x802C44CC;
            }
            0x802C44CC => {
                cyc += 4;
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                let b_taken = n.r[4] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C44E4;
                } else {
                    cur_pc = 0x802C44DC;
                }
            }
            0x802C44DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C44E4u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802C44E4 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7848)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C44FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C44F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c44f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C44F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C44FCu64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802C44FC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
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
                cur_pc = 0x802C457C;
            }
            0x802C457C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4584(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4584 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4AB0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                cur_pc = 0x802C4604;
            }
            0x802C4604 => {
                cyc += 8;
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.r[5] = n.r16((n.r[5] as u32).wrapping_add(0x7840)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4628; return;
                } else {
                    cur_pc = 0x802C4624;
                }
            }
            0x802C4624 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4628; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4628(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4628 => {
                cyc += 2;
                let b_taken = n.r[4] != 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7840), n.r[21] as u16);
                if b_taken {
                    cur_pc = 0x802C4640;
                } else {
                    cur_pc = 0x802C4630;
                }
            }
            0x802C4630 => {
                cyc += 2;
                let b_taken = n.r[5] == n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C469C; return;
                } else {
                    cur_pc = 0x802C4638;
                }
            }
            0x802C4638 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C4648;
                } else {
                    cur_pc = 0x802C4640;
                }
            }
            0x802C4640 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AB0), 0u32);
                cur_pc = 0x802C4648;
            }
            0x802C4648 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[21] as u32);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                n.fpu_w(32, 0, 0);
                if b_taken {
                    cur_pc = 0x802C4674;
                } else {
                    cur_pc = 0x802C4668;
                }
            }
            0x802C4668 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26C0));
                if b_taken {
                    cur_pc = 0x802C467C;
                } else {
                    cur_pc = 0x802C4674;
                }
            }
            0x802C4674 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26BC));
                cur_pc = 0x802C467C;
            }
            0x802C467C => {
                cyc += 8;
                n.fpu_s(2, 6, 0, 2);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7844)) as i32 as i64 as u64;
                n.r[5] = 0x10u64;
                n.fpu_s(0, 4, 4, 6);
                n.r[6] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802C469Cu64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c469c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C469C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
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
                cur_pc = 0x802C471C;
            }
            0x802C471C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4724(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4724 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[10]);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC1A)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC1B)) as u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x784C)) as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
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
                n.cycles = cyc; n.pc = 0x802C47A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c47a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C47A4 => {
                cyc += 12;
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7848)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | n.r[9];
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                let b_taken = n.r[10] == n.r[8];
                n.r[7] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4814; return;
                } else {
                    cur_pc = 0x802C47D4;
                }
            }
            0x802C47D4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = n.r[8] == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x784C), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x802C47FC;
                } else {
                    cur_pc = 0x802C47E0;
                }
            }
            0x802C47E0 => {
                cyc += 2;
                let b_taken = n.r[7] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4814; return;
                } else {
                    cur_pc = 0x802C47E8;
                }
            }
            0x802C47E8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802C47F4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802C47F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4814; return;
                } else {
                    cur_pc = 0x802C47FC;
                }
            }
            0x802C47FC => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4814; return;
                } else {
                    cur_pc = 0x802C4804;
                }
            }
            0x802C4804 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C480Cu64;
                n.r[4] = n.r[7];
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802C480C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7848), 0u32);
                n.cycles = cyc; n.pc = 0x802C4814; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4814(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4814 => {
                cyc += 31;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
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
                cur_pc = 0x802C488C;
            }
            0x802C488C => {
                cyc += 3;
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                cur_pc = 0x802C4894;
            }
            0x802C4894 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4a40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4A40 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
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
                n.r[5] = n.r[4];
                n.r[6] = n.r[4];
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[13] = 0x0u64;
                n.r[14] = 0x0u64;
                cur_pc = 0x802C4A8C;
            }
            0x802C4A8C => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4AF4; return;
                } else {
                    cur_pc = 0x802C4A94;
                }
            }
            0x802C4A94 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0xE9)) as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                cur_pc = 0x802C4A9C;
            }
            0x802C4A9C => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4AEC; return;
                } else {
                    cur_pc = 0x802C4AA4;
                }
            }
            0x802C4AA4 => {
                cyc += 5;
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                n.r[1] = 0x64u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[12] == n.r[1];
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C4AC0;
                } else {
                    cur_pc = 0x802C4AB8;
                }
            }
            0x802C4AB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802C4AC4;
                } else {
                    cur_pc = 0x802C4AC0;
                }
            }
            0x802C4AC0 => {
                cyc += 2;
                n.r[12] = 0x1u64;
                cur_pc = 0x802C4AC4;
            }
            0x802C4AC4 => {
                cyc += 5;
                n.r[13] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[14] != n.r[1];
                n.r[13] = n.r[13] | n.r[12];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C4A9C; return; }
                    cur_pc = 0x802C4A9C;
                } else {
                    n.cycles = cyc; n.pc = 0x802C4AD8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4ad8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4AD8 => {
                cyc += 5;
                n.w8(n.r[5] as u32, n.r[13] as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4A9C; return;
                } else {
                    cur_pc = 0x802C4AEC;
                }
            }
            0x802C4AEC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4A8C; return;
                } else {
                    cur_pc = 0x802C4AF4;
                }
            }
            0x802C4AF4 => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802C4B10;
                } else {
                    cur_pc = 0x802C4AFC;
                }
            }
            0x802C4AFC => {
                cyc += 6;
                n.r[4] = 0x8u64;
                n.r[14] = ((n.r[4] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                n.w8(n.r[5] as u32, n.r[13] as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802C4B10;
            }
            0x802C4B10 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x1470)) as u64;
                n.r[9] = 0x0u64;
                n.r[10] = 0x0u64;
                n.r[4] = 0x0u64;
                cur_pc = 0x802C4B24;
            }
            0x802C4B24 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4BA0; return;
                } else {
                    cur_pc = 0x802C4B2C;
                }
            }
            0x802C4B2C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[9]);
                n.r[31] = 0xFFFFFFFF802C4B54u64;
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[10]);
                n.cycles = cyc; n.pc = 0x8026FE6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4b54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4B54 => {
                cyc += 14;
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[1] = 0x8u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | n.r[2];
                let b_taken = n.r[10] != n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4B24; return;
                } else {
                    cur_pc = 0x802C4B8C;
                }
            }
            0x802C4B8C => {
                cyc += 5;
                n.w8(n.r[5] as u32, n.r[9] as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4B24; return;
                } else {
                    cur_pc = 0x802C4BA0;
                }
            }
            0x802C4BA0 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802C4BBC;
                } else {
                    cur_pc = 0x802C4BA8;
                }
            }
            0x802C4BA8 => {
                cyc += 6;
                n.r[4] = 0x8u64;
                n.r[10] = ((n.r[4] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << (n.r[10] as u32 & 31)) as i32 as i64 as u64;
                n.w8(n.r[5] as u32, n.r[9] as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802C4BBC;
            }
            0x802C4BBC => {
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
                n.r[2] = ((n.r[5] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4bf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4BF0 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.r[5] = n.r[4];
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[15] = 0x0u64;
                n.r[30] = 0x1u64;
                cur_pc = 0x802C4C38;
            }
            0x802C4C38 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4CF4; return;
                } else {
                    cur_pc = 0x802C4C40;
                }
            }
            0x802C4C40 => {
                cyc += 6;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0xE9)) as u64;
                n.r[12] = 0x0u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                n.r[14] = 0x0u64;
                cur_pc = 0x802C4C54;
            }
            0x802C4C54 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4CD8; return;
                } else {
                    cur_pc = 0x802C4C5C;
                }
            }
            0x802C4C5C => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[30] != n.r[1];
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C4C74;
                } else {
                    cur_pc = 0x802C4C68;
                }
            }
            0x802C4C68 => {
                cyc += 4;
                n.r[19] = n.r8(n.r[5] as u32) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[30] = 0x100u64;
                cur_pc = 0x802C4C74;
            }
            0x802C4C74 => {
                cyc += 4;
                n.r[30] = ((n.r[30] as u32) >> 1) as i32 as i64 as u64;
                n.r[17] = n.r[19] & n.r[30];
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4CA0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C4C84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4c84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4C84 => {
                cyc += 4;
                n.r[17] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[17] = n.r8((n.r[17] as u32).wrapping_add(0xD)) as u64;
                let b_taken = n.r[17] == n.r[12];
                if b_taken {
                    cur_pc = 0x802C4C98;
                } else {
                    cur_pc = 0x802C4C94;
                }
            }
            0x802C4C94 => {
                cyc += 2;
                n.r[13] = 0x0u64;
                cur_pc = 0x802C4C98;
            }
            0x802C4C98 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802C4CCC;
                } else {
                    cur_pc = 0x802C4CA0;
                }
            }
            0x802C4CA0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[11]);
                n.r[17] = 0x64u64;
                n.r[11] = n.r[12];
                n.r[31] = 0xFFFFFFFF802C4CBCu64;
                n.r[25] = n.r[8];
                n.cycles = cyc; n.pc = 0x802BF1F0; return;
            }
            0x802C4CBC => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                cur_pc = 0x802C4CCC;
            }
            0x802C4CCC => {
                cyc += 3;
                n.w8(n.r[11] as u32, n.r[17] as u8);
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4C54; return;
                } else {
                    cur_pc = 0x802C4CD8;
                }
            }
            0x802C4CD8 => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                n.w8((n.r[8] as u32).wrapping_add(0xEA), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x802C4CEC;
                } else {
                    cur_pc = 0x802C4CE0;
                }
            }
            0x802C4CE0 => {
                cyc += 4;
                n.r[13] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x6)) as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C4CEC;
            }
            0x802C4CEC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4C38; return;
                } else {
                    cur_pc = 0x802C4CF4;
                }
            }
            0x802C4CF4 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FC0), n.r[15] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4D0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4d0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4D0C => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4DA8; return;
                } else {
                    cur_pc = 0x802C4D14;
                }
            }
            0x802C4D14 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0xE9)) as u64;
                n.r[11] = 0x1u64;
                n.r[15] = 0x0u64;
                cur_pc = 0x802C4D20;
            }
            0x802C4D20 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4DA0; return;
                } else {
                    cur_pc = 0x802C4D28;
                }
            }
            0x802C4D28 => {
                cyc += 6;
                n.r[16] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0xEC)) as u64;
                n.r[1] = 0x64u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4D94; return;
                } else {
                    cur_pc = 0x802C4D40;
                }
            }
            0x802C4D40 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802C4D48;
            }
            0x802C4D48 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4D94; return;
                } else {
                    cur_pc = 0x802C4D50;
                }
            }
            0x802C4D50 => {
                cyc += 3;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0x52)) as u64;
                let b_taken = n.r[14] != n.r[11];
                if b_taken {
                    cur_pc = 0x802C4D60;
                } else {
                    cur_pc = 0x802C4D5C;
                }
            }
            0x802C4D5C => {
                cyc += 2;
                n.w8((n.r[12] as u32).wrapping_add(0x51), 0u64 as u8);
                cur_pc = 0x802C4D60;
            }
            0x802C4D60 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[12] as u32).wrapping_add(0x57)) as u64;
                let b_taken = n.r[16] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4D8C; return;
                } else {
                    cur_pc = 0x802C4D6C;
                }
            }
            0x802C4D6C => {
                cyc += 6;
                n.r[16] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0xEC)) as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4D8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C4D84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4d84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4D84 => {
                cyc += 3;
                n.r[16] = 0x1u64;
                n.w8((n.r[12] as u32).wrapping_add(0x51), n.r[16] as u8);
                cur_pc = 0x802C4D8C;
            }
            0x802C4D8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4D48; return;
                } else {
                    cur_pc = 0x802C4D94;
                }
            }
            0x802C4D94 => {
                cyc += 3;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4D20; return;
                } else {
                    cur_pc = 0x802C4DA0;
                }
            }
            0x802C4DA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4D0C; return;
                } else {
                    cur_pc = 0x802C4DA8;
                }
            }
            0x802C4DA8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x1470)) as u64;
                n.r[10] = 0x1u64;
                n.r[4] = 0x0u64;
                cur_pc = 0x802C4DB8;
            }
            0x802C4DB8 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4E28; return;
                } else {
                    cur_pc = 0x802C4DC0;
                }
            }
            0x802C4DC0 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C4DD4;
                } else {
                    cur_pc = 0x802C4DC8;
                }
            }
            0x802C4DC8 => {
                cyc += 4;
                n.r[9] = n.r8(n.r[5] as u32) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = 0x100u64;
                cur_pc = 0x802C4DD4;
            }
            0x802C4DD4 => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32) >> 1) as i32 as i64 as u64;
                n.r[11] = n.r[9] & n.r[10];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4E20; return;
                } else {
                    cur_pc = 0x802C4DE4;
                }
            }
            0x802C4DE4 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.r[31] = 0xFFFFFFFF802C4E04u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.cycles = cyc; n.pc = 0x8026FE8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4e04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4E04 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                cur_pc = 0x802C4E20;
            }
            0x802C4E20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4DB8; return;
                } else {
                    cur_pc = 0x802C4E28;
                }
            }
            0x802C4E28 => {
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
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C4E58 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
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
                n.r[6] = n.r[4];
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[8] = 0x0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[12] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802C4EA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4ea4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4EA4 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    cur_pc = 0x802C4EDC;
                } else {
                    cur_pc = 0x802C4EAC;
                }
            }
            0x802C4EAC => {
                cyc += 4;
                n.r[13] = n.r32((n.r[9] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C4ED4;
                } else {
                    cur_pc = 0x802C4EBC;
                }
            }
            0x802C4EBC => {
                cyc += 5;
                n.r[13] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C4ED4;
                } else {
                    cur_pc = 0x802C4ED0;
                }
            }
            0x802C4ED0 => {
                cyc += 2;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802C4ED4;
            }
            0x802C4ED4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C4EA4; return; }
                    cur_pc = 0x802C4EA4;
                } else {
                    cur_pc = 0x802C4EDC;
                }
            }
            0x802C4EDC => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                cur_pc = 0x802C4EEC;
            }
            0x802C4EEC => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4F0C; return;
                } else {
                    cur_pc = 0x802C4EF4;
                }
            }
            0x802C4EF4 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0xEB)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802C4F04;
                } else {
                    cur_pc = 0x802C4F00;
                }
            }
            0x802C4F00 => {
                cyc += 2;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802C4F04;
            }
            0x802C4F04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C4EEC; return; }
                    cur_pc = 0x802C4EEC;
                } else {
                    n.cycles = cyc; n.pc = 0x802C4F0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4f0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4F0C => {
                cyc += 13;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x63F0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[13] as u32) as u64;
                n.r[1] = 0x4u64;
                n.multu(n.r[13] as u32, n.r[12] as u32);
                n.r[12] = 0x64u64;
                n.r[13] = n.lo;
                n.divu(n.r[13] as u32, n.r[12] as u32);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802C4F44;
                } else {
                    cur_pc = 0x802C4F40;
                }
            }
            0x802C4F40 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C4F40); return;
            }
            0x802C4F44 => {
                cyc += 5;
                n.r[13] = n.lo;
                n.r[12] = n.lo;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C4F64;
                } else {
                    cur_pc = 0x802C4F58;
                }
            }
            0x802C4F58 => {
                cyc += 3;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802C4F68;
                } else {
                    cur_pc = 0x802C4F64;
                }
            }
            0x802C4F64 => {
                cyc += 2;
                n.r[12] = 0x0u64;
                cur_pc = 0x802C4F68;
            }
            0x802C4F68 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0x0u64;
                n.r[14] = 0x0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                cur_pc = 0x802C4F80;
            }
            0x802C4F80 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5010; return;
                } else {
                    cur_pc = 0x802C4F88;
                }
            }
            0x802C4F88 => {
                cyc += 5;
                n.r[17] = n.r32((n.r[9] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0xE9)) as u64;
                let b_taken = n.r[17] == n.r[1];
                n.r[16] = ((n.r[9] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4FD0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C4F9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c4f9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C4F9C => {
                cyc += 5;
                n.r[17] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[17] = n.r8((n.r[17] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[17] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C4FD0;
                } else {
                    cur_pc = 0x802C4FB0;
                }
            }
            0x802C4FB0 => {
                cyc += 3;
                n.r[17] = n.r8((n.r[9] as u32).wrapping_add(0xEB)) as u64;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    cur_pc = 0x802C4FC8;
                } else {
                    cur_pc = 0x802C4FBC;
                }
            }
            0x802C4FBC => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802C4FD0;
                } else {
                    cur_pc = 0x802C4FC4;
                }
            }
            0x802C4FC4 => {
                cyc += 2;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x802C4FC8;
            }
            0x802C4FC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802C4FD4;
                } else {
                    cur_pc = 0x802C4FD0;
                }
            }
            0x802C4FD0 => {
                cyc += 2;
                n.r[18] = 0x0u64;
                cur_pc = 0x802C4FD4;
            }
            0x802C4FD4 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802C5008;
                } else {
                    cur_pc = 0x802C4FDC;
                }
            }
            0x802C4FDC => {
                cyc += 6;
                n.r[13] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x8u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[1];
                n.r[13] = n.r[13] | n.r[18];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C4FD4; return; }
                    cur_pc = 0x802C4FD4;
                } else {
                    cur_pc = 0x802C4FF4;
                }
            }
            0x802C4FF4 => {
                cyc += 5;
                n.w8(n.r[6] as u32, n.r[13] as u8);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = 0x0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C4FD4; return; }
                    cur_pc = 0x802C4FD4;
                } else {
                    cur_pc = 0x802C5008;
                }
            }
            0x802C5008 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C4F80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C5010; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5010(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5010 => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802C502C;
                } else {
                    cur_pc = 0x802C5018;
                }
            }
            0x802C5018 => {
                cyc += 6;
                n.r[18] = 0x8u64;
                n.r[14] = ((n.r[18] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                n.w8(n.r[6] as u32, n.r[13] as u8);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802C502C;
            }
            0x802C502C => {
                cyc += 18;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x63F0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8(n.r[13] as u32) as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x1470)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x1470)) as u64;
                n.multu(n.r[13] as u32, n.r[12] as u32);
                n.r[12] = 0x64u64;
                n.r[9] = 0x0u64;
                n.r[10] = 0x0u64;
                n.r[13] = n.lo;
                n.divu(n.r[13] as u32, n.r[12] as u32);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802C5078;
                } else {
                    cur_pc = 0x802C5074;
                }
            }
            0x802C5074 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C5074); return;
            }
            0x802C5078 => {
                cyc += 5;
                n.r[13] = n.lo;
                n.r[12] = n.lo;
                cur_pc = 0x802C5088;
            }
            0x802C5088 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C50D0; return;
                } else {
                    cur_pc = 0x802C5090;
                }
            }
            0x802C5090 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C50A4;
                } else {
                    cur_pc = 0x802C5098;
                }
            }
            0x802C5098 => {
                cyc += 3;
                n.r[2] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C50A8; return;
                } else {
                    cur_pc = 0x802C50A4;
                }
            }
            0x802C50A4 => {
                cyc += 2;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802C50A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c50a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C50A8 => {
                cyc += 5;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[10] != n.r[1];
                n.r[9] = n.r[9] | n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5088; return;
                } else {
                    cur_pc = 0x802C50BC;
                }
            }
            0x802C50BC => {
                cyc += 5;
                n.w8(n.r[6] as u32, n.r[9] as u8);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5088; return;
                } else {
                    cur_pc = 0x802C50D0;
                }
            }
            0x802C50D0 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802C50EC;
                } else {
                    cur_pc = 0x802C50D8;
                }
            }
            0x802C50D8 => {
                cyc += 6;
                n.r[18] = 0x8u64;
                n.r[10] = ((n.r[18] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << (n.r[10] as u32 & 31)) as i32 as i64 as u64;
                n.w8(n.r[6] as u32, n.r[9] as u8);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802C50EC;
            }
            0x802C50EC => {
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
                n.r[2] = ((n.r[6] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5120(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5120 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C51A0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802C51A0 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802C51ACu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c51ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C51AC => {
                cyc += 33;
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x190u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE70u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x190u64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE70u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                cur_pc = 0x802C522C;
            }
            0x802C522C => {
                cyc += 5;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C5240u64;
                n.r[24] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5240(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5240 => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802C527Cu64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802C527C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C5290u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C5290 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C52A4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C52A4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C52B8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C52B8 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C52D0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802C52D0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C52E4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c52e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C52E4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802C52F8u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C52F8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C5308u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802C5308 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C531Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C531C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802C5330u64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5330(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5330 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C36), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C37), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C39), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C38), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C45), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C47), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C4A), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3A), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3B), 0u64 as u8);
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7C28)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7C2C)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[9] as u32);
                n.r[9] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[9] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA2), n.r[9] as u8);
                n.r[9] = 0x14u64;
                n.cycles = cyc; n.pc = 0x802C53B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c53b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C53B0 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3C), n.r[9] as u8);
                n.r[9] = 0x0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C43), n.r[9] as u8);
                n.r[9] = 0x1Eu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C4B), n.r[9] as u8);
                n.r[9] = 0xF0000u64;
                n.r[9] = n.r[9] | 0x423Fu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7C20), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7C24), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C40), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C41), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7C34), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C42), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = 0x9u64;
                n.r[8] = 0x9u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C5434u64;
                n.r[11] = 0x4268u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802C5434 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x9u64;
                n.r[5] = 0x64u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802C544Cu64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c544c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C544C => {
                cyc += 8;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[3] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802C546Cu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C546C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802C5480u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C5480 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C548Cu64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802C5AFC; return;
            }
            0x802C548C => {
                cyc += 7;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C54A8u64;
                n.r[6] = 0x1000u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802C54A8 => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C54DCu64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c54dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C54DC => {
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
            0x802C5508 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5674; return;
                } else {
                    cur_pc = 0x802C552C;
                }
            }
            0x802C552C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5674; return;
                } else {
                    cur_pc = 0x802C553C;
                }
            }
            0x802C553C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5674; return;
                } else {
                    cur_pc = 0x802C554C;
                }
            }
            0x802C554C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C55A0; return;
                } else {
                    cur_pc = 0x802C555C;
                }
            }
            0x802C555C => {
                cyc += 2;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5598; return;
                } else {
                    cur_pc = 0x802C5564;
                }
            }
            0x802C5564 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C5574u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802C5574 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5598; return;
                } else {
                    cur_pc = 0x802C5580;
                }
            }
            0x802C5580 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C5590u64;
                n.r[2] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5590(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5590 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5670; return;
                } else {
                    cur_pc = 0x802C5598;
                }
            }
            0x802C5598 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5674; return;
                } else {
                    cur_pc = 0x802C55A0;
                }
            }
            0x802C55A0 => {
                cyc += 6;
                n.r[2] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C55B8u64;
                n.r[2] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C55B8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C55C8u64;
                n.r[2] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C55C8 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[3] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802C55E4u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C55E4 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C5600u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C5600 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C5614u64;
                n.r[3] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C5614 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C5628u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C5628 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C5640u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5640(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5640 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C5654u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C5654 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C5668u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C5668 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    cur_pc = 0x802C5674;
                } else {
                    cur_pc = 0x802C5670;
                }
            }
            0x802C5670 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802C5674;
            }
            0x802C5674 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C5688 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802C56A8;
            }
            0x802C56A8 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C56BCu64;
                n.r[6] = 0x1000u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802C56BC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C56CCu64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C56CC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C56E4; return;
                } else {
                    cur_pc = 0x802C56DC;
                }
            }
            0x802C56DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C56E4u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c56e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C56E4 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C1C)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802C56FC;
                } else {
                    cur_pc = 0x802C56F4;
                }
            }
            0x802C56F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C56FCu64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802C56FC => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C5714 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802C573Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C573C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802C5750u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C5750 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802C5764u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C5764 => {
                cyc += 7;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802C5780u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802C5780 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802C5794u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5794(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5794 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802C57A8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C57A8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802C57BCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C57BC => {
                cyc += 7;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802C57D8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802C57D8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802C57ECu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C57EC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802C5800u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C5800 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C5814u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C5814 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C5828u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C5828 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C583Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c583c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C583C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C5850u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C5850 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C5860 => {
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
                cur_pc = 0x802C5890;
            }
            0x802C5890 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C58E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c58e0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C58E0 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C58ECu64;
                n.r[24] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802C58EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C58F4u64;
                n.cycles = cyc; n.pc = 0x802C7CB0; return;
            }
            0x802C58F4 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C5920u64;
                n.r[5] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802C5920 => {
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

pub fn f_802c5970(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5970 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[7] = 0x9u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C59A4u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802C59A4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C59B4 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C59F0u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802C59F0 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.w16((n.r[28] as u32).wrapping_add(0x6A), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x6C), n.r[12] as u16);
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5a14(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5A14 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C5A40u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802C5A40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5A48u64;
                n.cycles = cyc; n.pc = 0x802C7ECC; return;
            }
            0x802C5A48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5A50u64;
                n.cycles = cyc; n.pc = 0x802C7F28; return;
            }
            0x802C5A50 => {
                cyc += 23;
                n.r[8] = n.r[11];
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r[12];
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[25] = 0x78u64;
                n.r[30] = 0x78u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802C5AACu64;
                n.r[24] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802C5AAC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5AB4u64;
                n.cycles = cyc; n.pc = 0x802C7CB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5ab4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5AB4 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C5AE0u64;
                n.r[5] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802C5AE0 => {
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
            0x802C5AFC => {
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
                cur_pc = 0x802C5B2C;
            }
            0x802C5B2C => {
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
                n.r[31] = 0xFFFFFFFF802C5B58u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C5970; return;
            }
            0x802C5B58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5B60u64;
                n.cycles = cyc; n.pc = 0x802C7ECC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5b60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5B60 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802C5B7C;
                } else {
                    cur_pc = 0x802C5B6C;
                }
            }
            0x802C5B6C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5B74u64;
                n.cycles = cyc; n.pc = 0x802C61F0; return;
            }
            0x802C5B74 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5B7Cu64;
                n.cycles = cyc; n.pc = 0x802C7410; return;
            }
            0x802C5B7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5B84u64;
                n.cycles = cyc; n.pc = 0x802C7F28; return;
            }
            0x802C5B84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5B8Cu64;
                n.cycles = cyc; n.pc = 0x802C7DFC; return;
            }
            0x802C5B8C => {
                cyc += 8;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x4u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = n.r8((n.r[18] as u32).wrapping_add(0x7C48)) as u64;
                n.r[31] = 0xFFFFFFFF802C5BACu64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            0x802C5BAC => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x7C37)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5BE8; return;
                } else {
                    cur_pc = 0x802C5BBC;
                }
            }
            0x802C5BBC => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x7C38)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5BDC; return;
                } else {
                    cur_pc = 0x802C5BCC;
                }
            }
            0x802C5BCC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5BD4u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802C5BD4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5BE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C5BDC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5bdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5BDC => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C38), n.r[9] as u8);
                cur_pc = 0x802C5BE8;
            }
            0x802C5BE8 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802C5C04;
                } else {
                    cur_pc = 0x802C5BF4;
                }
            }
            0x802C5BF4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5BFCu64;
                n.cycles = cyc; n.pc = 0x802A77D0; return;
            }
            0x802C5BFC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C5C0C;
                } else {
                    cur_pc = 0x802C5C04;
                }
            }
            0x802C5C04 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5C0Cu64;
                n.cycles = cyc; n.pc = 0x802C617C; return;
            }
            0x802C5C0C => {
                cyc += 12;
                n.r[23] = 0x0u64;
                n.r[23] = n.r16(n.r[20] as u32) as i16 as i64 as u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w16(n.r[21] as u32, n.r[23] as u16);
                n.r[9] = n.r8(n.r[16] as u32) as u64;
                n.r[1] = 0x1u64;
                n.r[13] = 0x3E80u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[9] == n.r[1];
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C5C4C;
                } else {
                    cur_pc = 0x802C5C3C;
                }
            }
            0x802C5C3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5C44u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802C5C44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C5C54;
                } else {
                    cur_pc = 0x802C5C4C;
                }
            }
            0x802C5C4C => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                cur_pc = 0x802C5C54;
            }
            0x802C5C54 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7C37)) as i8 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5CCC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C5C64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5c64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5C64 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802C5CB8;
                } else {
                    cur_pc = 0x802C5C70;
                }
            }
            0x802C5C70 => {
                cyc += 3;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802C5CB0;
                } else {
                    cur_pc = 0x802C5C7C;
                }
            }
            0x802C5C7C => {
                cyc += 2;
                let b_taken = (n.r[9] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802C5C98;
                } else {
                    cur_pc = 0x802C5C84;
                }
            }
            0x802C5C84 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802C5CAC;
                } else {
                    cur_pc = 0x802C5C90;
                }
            }
            0x802C5C90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C5CB0;
                } else {
                    cur_pc = 0x802C5C98;
                }
            }
            0x802C5C98 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802C5CAC;
                } else {
                    cur_pc = 0x802C5CA4;
                }
            }
            0x802C5CA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C5CB0;
                } else {
                    cur_pc = 0x802C5CAC;
                }
            }
            0x802C5CAC => {
                cyc += 2;
                n.r[9] = 0x0u64;
                cur_pc = 0x802C5CB0;
            }
            0x802C5CB0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[9] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5CCC; return;
                } else {
                    cur_pc = 0x802C5CB8;
                }
            }
            0x802C5CB8 => {
                cyc += 5;
                n.r[1] = 0x42F00000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C5CCCu64;
                n.r[15] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5ccc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5CCC => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7C36)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802C5CE8;
                } else {
                    cur_pc = 0x802C5CDC;
                }
            }
            0x802C5CDC => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802C5CE8u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7C30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802C5CE8 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C5D00u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            0x802C5D00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5D08u64;
                n.cycles = cyc; n.pc = 0x802C71FC; return;
            }
            0x802C5D08 => {
                cyc += 13;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[25] = 0x78u64;
                n.r[30] = 0x78u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802C5D3Cu64;
                n.r[24] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802C5D3C => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5D80; return;
                } else {
                    cur_pc = 0x802C5D64;
                }
            }
            0x802C5D64 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802C5D78u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C5D78 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5D94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C5D80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5d80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5D80 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802C5D94u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C5D94 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5D9Cu64;
                n.cycles = cyc; n.pc = 0x802C7CB0; return;
            }
            0x802C5D9C => {
                cyc += 19;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C39), 0u64 as u8);
                n.r[11] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[1] = 0x5u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x6400)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x0u64;
                let b_taken = n.r[11] == n.r[1];
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6070; return;
                } else {
                    cur_pc = 0x802C5DE8;
                }
            }
            0x802C5DE8 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x802C5E28;
                } else {
                    cur_pc = 0x802C5DF4;
                }
            }
            0x802C5DF4 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x802C5E28;
                } else {
                    cur_pc = 0x802C5DFC;
                }
            }
            0x802C5DFC => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x802C5E28;
                } else {
                    cur_pc = 0x802C5E04;
                }
            }
            0x802C5E04 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5E30; return;
                } else {
                    cur_pc = 0x802C5E0C;
                }
            }
            0x802C5E0C => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7C24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5E30; return;
                } else {
                    cur_pc = 0x802C5E20;
                }
            }
            0x802C5E20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5E34; return;
                } else {
                    cur_pc = 0x802C5E28;
                }
            }
            0x802C5E28 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5E34; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C5E30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5e30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5E30 => {
                cyc += 2;
                n.r[11] = 0x2u64;
                cur_pc = 0x802C5E34;
            }
            0x802C5E34 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5E3Cu64;
                n.r[24] = 0x9u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802C5E3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5E44u64;
                n.r[24] = 0x9u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802C5E44 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5E4Cu64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802C5E4C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x742B)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C5E84;
                } else {
                    cur_pc = 0x802C5E5C;
                }
            }
            0x802C5E5C => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x5u64;
                if b_taken {
                    cur_pc = 0x802C5E84;
                } else {
                    cur_pc = 0x802C5E68;
                }
            }
            0x802C5E68 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C5E84;
                } else {
                    cur_pc = 0x802C5E70;
                }
            }
            0x802C5E70 => {
                cyc += 6;
                n.r[2] = 0x2u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C39), n.r[2] as u8);
                cur_pc = 0x802C5E84;
            }
            0x802C5E84 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] != 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C5F1C; return;
                } else {
                    cur_pc = 0x802C5E94;
                }
            }
            0x802C5E94 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802C5EB4u64;
                n.r[24] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5eb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5EB4 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802C5ED0;
                } else {
                    cur_pc = 0x802C5EC4;
                }
            }
            0x802C5EC4 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[28] as u32).wrapping_add(0x9C)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6070; return;
                } else {
                    cur_pc = 0x802C5ED0;
                }
            }
            0x802C5ED0 => {
                cyc += 4;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6018; return;
                } else {
                    cur_pc = 0x802C5EE0;
                }
            }
            0x802C5EE0 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6018; return;
                } else {
                    cur_pc = 0x802C5EE8;
                }
            }
            0x802C5EE8 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6018; return;
                } else {
                    cur_pc = 0x802C5EF0;
                }
            }
            0x802C5EF0 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6070; return;
                } else {
                    cur_pc = 0x802C5EF8;
                }
            }
            0x802C5EF8 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7C20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[3] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6018; return;
                } else {
                    cur_pc = 0x802C5F0C;
                }
            }
            0x802C5F0C => {
                cyc += 4;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6018; return;
                } else {
                    cur_pc = 0x802C5F1C;
                }
            }
            0x802C5F1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C5F24u64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            0x802C5F24 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802C5F34u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C36), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5f34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5F34 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802C5F48;
                } else {
                    cur_pc = 0x802C5F44;
                }
            }
            0x802C5F44 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802C5F48;
            }
            0x802C5F48 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802C5F58;
                } else {
                    cur_pc = 0x802C5F54;
                }
            }
            0x802C5F54 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C5F58;
            }
            0x802C5F58 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802C5F6C;
                } else {
                    cur_pc = 0x802C5F64;
                }
            }
            0x802C5F64 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C5F6C;
            }
            0x802C5F6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6030; return;
                } else {
                    cur_pc = 0x802C5F74;
                }
            }
            0x802C5F74 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6030; return;
                } else {
                    cur_pc = 0x802C5F80;
                }
            }
            0x802C5F80 => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x7C37)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C36), 0u64 as u8);
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6080; return;
                } else {
                    cur_pc = 0x802C5F98;
                }
            }
            0x802C5F98 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x7C38)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6080; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C5FA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c5fa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C5FA8 => {
                cyc += 6;
                n.r[3] = 0x5u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C38), n.r[3] as u8);
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[3] as i64) < 0;
                n.r[1] = if (n.r[3] as i64) < (40i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802C5FE0;
                } else {
                    cur_pc = 0x802C5FC0;
                }
            }
            0x802C5FC0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[3] as i64) < (80i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802C5FD8;
                } else {
                    cur_pc = 0x802C5FC8;
                }
            }
            0x802C5FC8 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6000; return;
                } else {
                    cur_pc = 0x802C5FD0;
                }
            }
            0x802C5FD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0x4Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6000; return;
                } else {
                    cur_pc = 0x802C5FD8;
                }
            }
            0x802C5FD8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0x28u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6000; return;
                } else {
                    cur_pc = 0x802C5FE0;
                }
            }
            0x802C5FE0 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (-24i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[3] as i64) < (-50i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802C5FFC;
                } else {
                    cur_pc = 0x802C5FEC;
                }
            }
            0x802C5FEC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6000; return;
                } else {
                    cur_pc = 0x802C5FF4;
                }
            }
            0x802C5FF4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0xFFFFFFFFFFFFFFCEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6000; return;
                } else {
                    cur_pc = 0x802C5FFC;
                }
            }
            0x802C5FFC => {
                cyc += 2;
                n.r[3] = 0xFFFFFFFFFFFFFFE7u64;
                n.cycles = cyc; n.pc = 0x802C6000; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

