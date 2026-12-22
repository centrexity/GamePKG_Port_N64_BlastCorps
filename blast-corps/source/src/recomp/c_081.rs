// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8028911C {
            if v_pc < 0x802888CC {
                if v_pc < 0x8028842C {
                    if v_pc < 0x80288208 {
                        if v_pc >= 0x80288060 && v_pc <= 0x802880E0 { f_80288060(n); }
                        else                         if v_pc >= 0x802880E8 && v_pc <= 0x80288164 { f_802880e8(n); }
                        else                         if v_pc >= 0x8028816C && v_pc <= 0x802881D8 { f_8028816c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80288208 && v_pc <= 0x8028829C { f_80288208(n); }
                        else                         if v_pc >= 0x802882AC && v_pc <= 0x802882AC { f_802882ac(n); }
                        else                         if v_pc >= 0x8028832C && v_pc <= 0x8028832C { f_8028832c(n); }
                        else                         if v_pc >= 0x802883AC && v_pc <= 0x802883AC { f_802883ac(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80288634 {
                        if v_pc >= 0x8028842C && v_pc <= 0x8028842C { f_8028842c(n); }
                        else                         if v_pc >= 0x802884AC && v_pc <= 0x802884AC { f_802884ac(n); }
                        else                         if v_pc >= 0x8028852C && v_pc <= 0x8028852C { f_8028852c(n); }
                        else                         if v_pc >= 0x802885AC && v_pc <= 0x8028862C { f_802885ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80288634 && v_pc <= 0x802886C4 { f_80288634(n); }
                        else                         if v_pc >= 0x802886D4 && v_pc <= 0x80288774 { f_802886d4(n); }
                        else                         if v_pc >= 0x80288780 && v_pc <= 0x8028879C { f_80288780(n); }
                        else                         if v_pc >= 0x8028881C && v_pc <= 0x802888C0 { f_8028881c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80288CB0 {
                    if v_pc < 0x80288A50 {
                        if v_pc >= 0x802888CC && v_pc <= 0x802888FC { f_802888cc(n); }
                        else                         if v_pc >= 0x80288928 && v_pc <= 0x80288928 { f_80288928(n); }
                        else                         if v_pc >= 0x802889A8 && v_pc <= 0x80288A1C { f_802889a8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80288A50 && v_pc <= 0x80288AE0 { f_80288a50(n); }
                        else                         if v_pc >= 0x80288AE8 && v_pc <= 0x80288B78 { f_80288ae8(n); }
                        else                         if v_pc >= 0x80288B80 && v_pc <= 0x80288C0C { f_80288b80(n); }
                        else                         if v_pc >= 0x80288C10 && v_pc <= 0x80288C30 { f_80288c10(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80288F18 {
                        if v_pc >= 0x80288CB0 && v_pc <= 0x80288D24 { f_80288cb0(n); }
                        else                         if v_pc >= 0x80288D4C && v_pc <= 0x80288DDC { f_80288d4c(n); }
                        else                         if v_pc >= 0x80288DF0 && v_pc <= 0x80288E78 { f_80288df0(n); }
                        else                         if v_pc >= 0x80288E80 && v_pc <= 0x80288EE8 { f_80288e80(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80288F18 && v_pc <= 0x80288F80 { f_80288f18(n); }
                        else                         if v_pc >= 0x80288FA8 && v_pc <= 0x80288FFC { f_80288fa8(n); }
                        else                         if v_pc >= 0x80289004 && v_pc <= 0x80289004 { f_80289004(n); }
                        else                         if v_pc >= 0x80289084 && v_pc <= 0x80289118 { f_80289084(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80289838 {
                if v_pc < 0x80289440 {
                    if v_pc < 0x80289264 {
                        if v_pc >= 0x8028911C && v_pc <= 0x8028916C { f_8028911c(n); }
                        else                         if v_pc >= 0x80289170 && v_pc <= 0x80289170 { f_80289170(n); }
                        else                         if v_pc >= 0x802891F0 && v_pc <= 0x802891F0 { f_802891f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80289264 && v_pc <= 0x80289264 { f_80289264(n); }
                        else                         if v_pc >= 0x802892E4 && v_pc <= 0x80289378 { f_802892e4(n); }
                        else                         if v_pc >= 0x8028937C && v_pc <= 0x802893E4 { f_8028937c(n); }
                        else                         if v_pc >= 0x802893EC && v_pc <= 0x8028943C { f_802893ec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028966C {
                        if v_pc >= 0x80289440 && v_pc <= 0x80289440 { f_80289440(n); }
                        else                         if v_pc >= 0x802894C0 && v_pc <= 0x802894C0 { f_802894c0(n); }
                        else                         if v_pc >= 0x80289544 && v_pc <= 0x80289544 { f_80289544(n); }
                        else                         if v_pc >= 0x802895C4 && v_pc <= 0x80289654 { f_802895c4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028966C && v_pc <= 0x802896D4 { f_8028966c(n); }
                        else                         if v_pc >= 0x802896DC && v_pc <= 0x8028972C { f_802896dc(n); }
                        else                         if v_pc >= 0x80289730 && v_pc <= 0x80289730 { f_80289730(n); }
                        else                         if v_pc >= 0x802897B0 && v_pc <= 0x80289830 { f_802897b0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80289C34 {
                    if v_pc < 0x80289A24 {
                        if v_pc >= 0x80289838 && v_pc <= 0x80289838 { f_80289838(n); }
                        else                         if v_pc >= 0x802898B8 && v_pc <= 0x80289948 { f_802898b8(n); }
                        else                         if v_pc >= 0x80289960 && v_pc <= 0x802899C8 { f_80289960(n); }
                        else                         if v_pc >= 0x802899D0 && v_pc <= 0x80289A20 { f_802899d0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80289A24 && v_pc <= 0x80289A24 { f_80289a24(n); }
                        else                         if v_pc >= 0x80289AA4 && v_pc <= 0x80289B24 { f_80289aa4(n); }
                        else                         if v_pc >= 0x80289B28 && v_pc <= 0x80289B94 { f_80289b28(n); }
                        else                         if v_pc >= 0x80289B9C && v_pc <= 0x80289C24 { f_80289b9c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80289E08 {
                        if v_pc >= 0x80289C34 && v_pc <= 0x80289C40 { f_80289c34(n); }
                        else                         if v_pc >= 0x80289C94 && v_pc <= 0x80289CE8 { f_80289c94(n); }
                        else                         if v_pc >= 0x80289CFC && v_pc <= 0x80289D68 { f_80289cfc(n); }
                        else                         if v_pc >= 0x80289D7C && v_pc <= 0x80289DB4 { f_80289d7c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80289E08 && v_pc <= 0x80289E08 { f_80289e08(n); }
                        else                         if v_pc >= 0x80289E3C && v_pc <= 0x80289ED0 { f_80289e3c(n); }
                        else                         if v_pc >= 0x80289EDC && v_pc <= 0x80289F74 { f_80289edc(n); }
                        else                         if v_pc >= 0x80289F78 && v_pc <= 0x80289FD0 { f_80289f78(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80288060 || nxt > 0x80289FD0 { return; }
    }
}

pub fn f_80288060(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288060 => {
                cyc += 3;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                cur_pc = 0x80288068;
            }
            0x80288068 => {
                cyc += 31;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13DC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = 0xA14u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = 0x141Eu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[25] as u32);
                cur_pc = 0x802880E0;
            }
            0x802880E0 => {
                cyc += 3;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802880E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802880e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802880E8 => {
                cyc += 11;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = 0xFFFFFFFF80288114u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x2400)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A378; return;
            }
            0x80288114 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x13D8)) as i16 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80288138;
                } else {
                    cur_pc = 0x80288130;
                }
            }
            0x80288130 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[25];
                if b_taken {
                    cur_pc = 0x80288140;
                } else {
                    cur_pc = 0x80288138;
                }
            }
            0x80288138 => {
                cyc += 3;
                n.r[17] = 0xFFFFFFFF80360000u64;
                n.r[17] = n.r16((n.r[17] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                cur_pc = 0x80288140;
            }
            0x80288140 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x13D8)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80288164;
                } else {
                    cur_pc = 0x8028815C;
                }
            }
            0x8028815C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028816C; return;
                } else {
                    cur_pc = 0x80288164;
                }
            }
            0x80288164 => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028816C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028816c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028816C => {
                cyc += 27;
                n.r[12] = 0x44u64;
                n.r[11] = 0x97u64;
                n.r[13] = 0xFu64;
                n.r[14] = 0xFu64;
                n.r[15] = 0x1u64;
                n.r[24] = 0xFFu64;
                n.r[8] = 0xFFu64;
                n.r[25] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.r[31] = 0xFFFFFFFF802881D8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x802881D8 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80288208; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288208(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288208 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80288220 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80288228;
            }
            0x80288228 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x13C8), 0u64 as u8);
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (50i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80288228; return; }
                    cur_pc = 0x80288228;
                } else {
                    cur_pc = 0x80288250;
                }
            }
            0x80288250 => {
                cyc += 13;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xB8C), 0u64 as u8);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xB8D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xB90), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1400)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[9] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80288284 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xB8C)) as u64;
                cur_pc = 0x8028828C;
            }
            0x8028828C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288694; return;
                } else {
                    cur_pc = 0x8028829C;
                }
            }
            0x8028829C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0xB8D)) as u64;
                let b_taken = n.r[15] != 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288694; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802882AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802882ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802882AC => {
                cyc += 33;
                n.w32((n.r[1] as u32).wrapping_add(0xB78), n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xB7C), n.r[6] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[4] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802C0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xB80), n.r[7] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xB88), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13D0), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xB84), 0u64 as u8);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[11] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16(n.r[12] as u32, n.r[11] as u16);
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w16((n.r[15] as u32).wrapping_add(0x2), n.r[14] as u16);
                n.w16((n.r[24] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028832C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028832c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028832C => {
                cyc += 33;
                n.w16((n.r[25] as u32).wrapping_add(0xA), 0u64 as u16);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x1D)) as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[11] as u32).wrapping_add(0xC), n.r[10] as u8);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x1E)) as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0xD), n.r[13] as u8);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x1F)) as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[25] as u32).wrapping_add(0xE), n.r[24] as u8);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x20)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w8((n.r[11] as u32).wrapping_add(0xF), n.r[10] as u8);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802883AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802883ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802883AC => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[14] as u32).wrapping_add(0x10), n.r[13] as u16);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x12), n.r[24] as u16);
                n.w16((n.r[9] as u32).wrapping_add(0x18), 0u64 as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x17)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1A), n.r[12] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x1D)) as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1C), n.r[15] as u8);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x1E)) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028842C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028842c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028842C => {
                cyc += 33;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[10] as u32).wrapping_add(0x1D), n.r[9] as u8);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x1F)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[13] as u32).wrapping_add(0x1E), n.r[12] as u8);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x20)) as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1F), n.r[15] as u8);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x20), n.r[9] as u16);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[13] = (0u32.wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x22), n.r[13] as u16);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x16)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x28), n.r[25] as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802884AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802884ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802884AC => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x17)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x2A), n.r[12] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x1D)) as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x2C), n.r[15] as u8);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x1E)) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[10] as u32).wrapping_add(0x2D), n.r[9] as u8);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x1F)) as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x2E), n.r[12] as u8);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x20)) as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x2F), n.r[15] as u8);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.cycles = cyc; n.pc = 0x8028852C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028852c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028852C => {
                cyc += 33;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[10] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x30), n.r[10] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[14] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x32), n.r[14] as u16);
                n.w16((n.r[24] as u32).wrapping_add(0x38), 0u64 as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x17)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x3A), n.r[10] as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x1D)) as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x3C), n.r[13] as u8);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x802885AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802885ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802885AC => {
                cyc += 15;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x1E)) as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[25] as u32).wrapping_add(0x3D), n.r[24] as u8);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x1F)) as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x3E), n.r[10] as u8);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x20)) as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x3F), n.r[13] as u8);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[15] as u32).wrapping_add(0x22)) as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80288608;
                } else {
                    cur_pc = 0x802885E8;
                }
            }
            0x802885E8 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x80288614;
                } else {
                    cur_pc = 0x802885F0;
                }
            }
            0x802885F0 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x80288620;
                } else {
                    cur_pc = 0x802885F8;
                }
            }
            0x802885F8 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x8028862C;
                } else {
                    cur_pc = 0x80288600;
                }
            }
            0x80288600 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288634; return;
                } else {
                    cur_pc = 0x80288608;
                }
            }
            0x80288608 => {
                cyc += 3;
                n.r[24] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288634; return;
                } else {
                    cur_pc = 0x80288614;
                }
            }
            0x80288614 => {
                cyc += 3;
                n.r[25] = 0x8u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288634; return;
                } else {
                    cur_pc = 0x80288620;
                }
            }
            0x80288620 => {
                cyc += 3;
                n.r[9] = 0x10u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288634; return;
                } else {
                    cur_pc = 0x8028862C;
                }
            }
            0x8028862C => {
                cyc += 3;
                n.r[10] = 0x20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80288634; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288634(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288634 => {
                cyc += 15;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x16)) as u64;
                n.r[13] = n.r8((n.r[11] as u32).wrapping_add(0x17)) as u64;
                n.r[2] = 0x1u64;
                n.multu(n.r[12] as u32, n.r[13] as u32);
                n.r[14] = n.lo;
                n.multu(n.r[14] as u32, n.r[15] as u32);
                n.r[24] = n.lo;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[25] = ((n.r[24] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80288678;
                } else {
                    cur_pc = 0x80288670;
                }
            }
            0x80288670 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80288678;
            }
            0x80288678 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xBB4), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xBB0), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xB8C), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x80288698;
                } else {
                    cur_pc = 0x80288694;
                }
            }
            0x80288694 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80288698;
            }
            0x80288698 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802886A0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF60)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xB8C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x9C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x98), 0u32);
                let b_taken = n.r[14] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x97), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802886E4; return;
                } else {
                    cur_pc = 0x802886C4;
                }
            }
            0x802886C4 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0xB8D)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288DDC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802886D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802886d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802886D4 => {
                cyc += 4;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xB8D), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288DDC; return;
                } else {
                    cur_pc = 0x802886E4;
                }
            }
            0x802886E4 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xB8C), 0u64 as u8);
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0xB84)) as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1A)) as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288A9C; return;
                } else {
                    cur_pc = 0x8028870C;
                }
            }
            0x8028870C => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288A88; return;
                } else {
                    cur_pc = 0x80288718;
                }
            }
            0x80288718 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[8] as u32).wrapping_add(0x19)) as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288A88; return;
                } else {
                    cur_pc = 0x8028872C;
                }
            }
            0x8028872C => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x96), 0u64 as u8);
                n.r[1] = if (n.r[13] as i64) < (50i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288790; return;
                } else {
                    cur_pc = 0x80288740;
                }
            }
            0x80288740 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x13C8)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80288768;
                } else {
                    cur_pc = 0x8028875C;
                }
            }
            0x8028875C => {
                cyc += 3;
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x96), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x80288774;
                } else {
                    cur_pc = 0x80288768;
                }
            }
            0x80288768 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[10] as u32);
                cur_pc = 0x80288774;
            }
            0x80288774 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x96)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288790; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80288780; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288780(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288780 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (50i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288740; return;
                } else {
                    cur_pc = 0x80288790;
                }
            }
            0x80288790 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x96)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288A50; return;
                } else {
                    cur_pc = 0x8028879C;
                }
            }
            0x8028879C => {
                cyc += 32;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = 0x1u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0xB78)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x13C8), n.r[13] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0xB7C)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13C4), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0xB80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13C0), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x13BC), n.r[12] as u32);
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF8028881Cu64;
                n.r[5] = n.r8((n.r[15] as u32).wrapping_add(0x1B)) as u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028881c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028881C => {
                cyc += 13;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[25] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.fpu_w(32, 4, 4);
                n.r[7] = 0x0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF80288850u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80288850 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[24] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[4] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80288868u64;
                n.r[5] = n.r[9];
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x80288868 => {
                cyc += 22;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[1] = 0x42000000u64;
                n.r[10] = n.r16((n.r[8] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = ((n.r[16] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[11] as u32);
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 8);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.fpu_s(3, 18, 10, 16);
                n.r[7] = 0x0u64;
                n.r[6] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF802888C0u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            0x802888C0 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF802888CCu64;
                n.r[5] = 0x167u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802888cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802888CC => {
                cyc += 12;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_mtc1(6, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_w(32, 4, 4);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802888FCu64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x802888FC => {
                cyc += 11;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80288928u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288928(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288928 => {
                cyc += 33;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x44));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(2, 16, 8, 10);
                n.r[14] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x40));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 16, 0);
                n.r[25] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[11] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = n.fpu_mfc1(18);
                n.r[15] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13B8), n.r[10] as u16);
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 4, 6);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.fpu_s(13, 10, 8, 0);
                n.r[13] = n.fpu_mfc1(10);
                n.w16((n.r[1] as u32).wrapping_sub(0x13B6), n.r[13] as u16);
                n.cycles = cyc; n.pc = 0x802889A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802889a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802889A8 => {
                cyc += 29;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 16, 18);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[9] = n.fpu_mfc1(6);
                n.w16((n.r[1] as u32).wrapping_sub(0x13B4), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x13B2), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13B0), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13AE), 0u64 as u16);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13AC), 0u64 as u16);
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x15)) as u64;
                n.r[4] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80288A1Cu64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x80288A1C => {
                cyc += 13;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[10] as u32).wrapping_add(0x14)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[2] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x13B1), n.r[12] as u8);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288A58; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80288A50; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288a50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288A50 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x97), n.r[8] as u8);
                cur_pc = 0x80288A58;
            }
            0x80288A58 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x80288A88;
                } else {
                    cur_pc = 0x80288A6C;
                }
            }
            0x80288A6C => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[15] as u32).wrapping_add(0x19)) as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028872C; return;
                } else {
                    cur_pc = 0x80288A88;
                }
            }
            0x80288A88 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0xB84)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0xB84), n.r[25] as u8);
                cur_pc = 0x80288A9C;
            }
            0x80288A9C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), 0u32);
                cur_pc = 0x80288AA0;
            }
            0x80288AA0 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[11] as u32) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288BF8; return;
                } else {
                    cur_pc = 0x80288AC0;
                }
            }
            0x80288AC0 => {
                cyc += 6;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xB8C), n.r[15] as u8);
                n.r[16] = n.r8((n.r[11] as u32).wrapping_add(0x16)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288AF0; return;
                } else {
                    cur_pc = 0x80288AD8;
                }
            }
            0x80288AD8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288B44; return;
                } else {
                    cur_pc = 0x80288AE0;
                }
            }
            0x80288AE0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288B80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80288AE8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288ae8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288AE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288BB8; return;
                } else {
                    cur_pc = 0x80288AF0;
                }
            }
            0x80288AF0 => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[12] as u32) as i16 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x36), n.r[13] as u16);
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                let b_taken = n.r[10] != n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288BB8; return;
                } else {
                    cur_pc = 0x80288B24;
                }
            }
            0x80288B24 => {
                cyc += 8;
                n.r[15] = 0x1u64;
                n.w8((n.r[9] as u32).wrapping_add(0x16), n.r[15] as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13B0), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288BB8; return;
                } else {
                    cur_pc = 0x80288B44;
                }
            }
            0x80288B44 => {
                cyc += 13;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x36), n.r[24] as u16);
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                let b_taken = n.r[9] != n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288BB8; return;
                } else {
                    cur_pc = 0x80288B78;
                }
            }
            0x80288B78 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[15] as u32).wrapping_add(0x18), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288BB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80288B80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288b80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288B80 => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x36), n.r[12] as u16);
                n.r[9] = n.r16((n.r[13] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                let b_taken = n.r[9] != n.r[12];
                if b_taken {
                    cur_pc = 0x80288BB8;
                } else {
                    cur_pc = 0x80288BB4;
                }
            }
            0x80288BB4 => {
                cyc += 2;
                n.w8(n.r[13] as u32, 0u64 as u8);
                cur_pc = 0x80288BB8;
            }
            0x80288BB8 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[14] as u32).wrapping_add(0x17)) as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                let b_taken = n.r[25] != n.r[8];
                if b_taken {
                    cur_pc = 0x80288BF8;
                } else {
                    cur_pc = 0x80288BDC;
                }
            }
            0x80288BDC => {
                cyc += 8;
                n.r[10] = 0x3u64;
                n.w8((n.r[14] as u32).wrapping_add(0x16), n.r[10] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13B0), 0u64 as u16);
                cur_pc = 0x80288BF8;
            }
            0x80288BF8 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (50i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288AA0; return;
                } else {
                    cur_pc = 0x80288C0C;
                }
            }
            0x80288C0C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), 0u32);
                n.cycles = cyc; n.pc = 0x80288C10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288c10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288C10 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288D4C; return;
                } else {
                    cur_pc = 0x80288C30;
                }
            }
            0x80288C30 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[11] as u32).wrapping_add(0x14)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0xC), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[25] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.multu(n.r[24] as u32, n.r[25] as u32);
                n.r[10] = n.lo;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x94), n.r[11] as u16);
                n.r[9] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as i32) >> 16) as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80288CB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288cb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288CB0 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0xB88)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288D4C; return;
                } else {
                    cur_pc = 0x80288CDC;
                }
            }
            0x80288CDC => {
                cyc += 11;
                n.w32((n.r[14] as u32).wrapping_add(0x8), n.r[12] as u32);
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x94)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[15] as u32).wrapping_add(0x1C)) as u64;
                n.r[8] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.div(n.r[8] as i32, n.r[13] as i32);
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x80288D0C;
                } else {
                    cur_pc = 0x80288D08;
                }
            }
            0x80288D08 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80288D08); return;
            }
            0x80288D0C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[13] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80288D24;
                } else {
                    cur_pc = 0x80288D18;
                }
            }
            0x80288D18 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80288D24;
                } else {
                    cur_pc = 0x80288D20;
                }
            }
            0x80288D20 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80288D20); return;
            }
            0x80288D24 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.lo;
                n.r[11] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = (0u32.wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13B6), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x13AE), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x80288D4C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288d4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288D4C => {
                cyc += 23;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1A), n.r[10] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[14] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x18), n.r[15] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[13] as u32).wrapping_add(0x1C)) as i16 as i64 as u64;
                cur_pc = 0x80288DA4;
            }
            0x80288DA4 => {
                cyc += 7;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1C), n.r[11] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (50i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288C10; return;
                } else {
                    cur_pc = 0x80288DC0;
                }
            }
            0x80288DC0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0xB8C)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80288DDC;
                } else {
                    cur_pc = 0x80288DD0;
                }
            }
            0x80288DD0 => {
                cyc += 4;
                n.r[14] = 0x3u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xB8D), n.r[14] as u8);
                cur_pc = 0x80288DDC;
            }
            0x80288DDC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288df0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288DF0 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFD00)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x300), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0xB8C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x304), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                let b_taken = n.r[25] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289EDC; return;
                } else {
                    cur_pc = 0x80288E30;
                }
            }
            0x80288E30 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80288E38u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80289EF4; return;
            }
            0x80288E38 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2FC), 0u32);
                cur_pc = 0x80288E3C;
            }
            0x80288E3C => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288F50; return;
                } else {
                    cur_pc = 0x80288E5C;
                }
            }
            0x80288E5C => {
                cyc += 3;
                n.r[16] = n.r8((n.r[11] as u32).wrapping_add(0x16)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288E80; return;
                } else {
                    cur_pc = 0x80288E68;
                }
            }
            0x80288E68 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288EB4; return;
                } else {
                    cur_pc = 0x80288E70;
                }
            }
            0x80288E70 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288EE8; return;
                } else {
                    cur_pc = 0x80288E78;
                }
            }
            0x80288E78 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288F18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80288E80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288e80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288E80 => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x13B0)) as i16 as i64 as u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x25C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288F18; return;
                } else {
                    cur_pc = 0x80288EB4;
                }
            }
            0x80288EB4 => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x13B0)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x25C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288F18; return;
                } else {
                    cur_pc = 0x80288EE8;
                }
            }
            0x80288EE8 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x13B0)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x25C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x80288F18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288f18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288F18 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0xCC), n.r[14] as u8);
                n.r[31] = 0xFFFFFFFF80288F34u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x25C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028A0A0; return;
            }
            0x80288F34 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0xD0), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[11] as u32);
                cur_pc = 0x80288F50;
            }
            0x80288F50 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (50i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2FC), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288E3C; return;
                } else {
                    cur_pc = 0x80288F64;
                }
            }
            0x80288F64 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80288F70u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028A1D0; return;
            }
            0x80288F70 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F8), 0u32);
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289ED0; return;
                } else {
                    cur_pc = 0x80288F80;
                }
            }
            0x80288F80 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2F8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[15] as u32) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2FC), n.r[10] as u32);
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[24] == n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289B28; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80288FA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80288fa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80288FA8 => {
                cyc += 15;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[13] as u32).wrapping_add(0x22)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289004; return;
                } else {
                    cur_pc = 0x80288FE4;
                }
            }
            0x80288FE4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289264; return;
                } else {
                    cur_pc = 0x80288FEC;
                }
            }
            0x80288FEC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289544; return;
                } else {
                    cur_pc = 0x80288FF4;
                }
            }
            0x80288FF4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289838; return;
                } else {
                    cur_pc = 0x80288FFC;
                }
            }
            0x80288FFC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289B28; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80289004; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289004(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289004 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[10] as u32);
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = 0xFFFFFFFFFD000000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0x7u64;
                n.r[8] = ((n.r[25] as u32) << 21) as i32 as i64 as u64;
                n.r[14] = n.r[8] | n.r[1];
                n.r[1] = 0x100000u64;
                n.r[9] = n.r[14] | n.r[1];
                n.w32(n.r[12] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[11] as u32);
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[14] = n.r[8] & 0x7u64;
                n.r[9] = ((n.r[14] as u32) << 21) as i32 as i64 as u64;
                n.r[12] = n.r[9] | n.r[1];
                n.cycles = cyc; n.pc = 0x80289084; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289084(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289084 => {
                cyc += 33;
                n.r[1] = 0x100000u64;
                n.r[13] = n.r[12] | n.r[1];
                n.w32(n.r[10] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = 0x7080000u64;
                n.r[15] = n.r[15] | 0x200u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE6000000u64;
                n.r[10] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[25] as u32);
                n.w32(n.r[14] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x16)) as u64;
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x17)) as u64;
                n.multu(n.r[24] as u32, n.r[25] as u32);
                n.r[8] = n.lo;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as i32) >> 2) as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x80289104;
            }
            0x80289104 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80289118;
                } else {
                    cur_pc = 0x80289110;
                }
            }
            0x80289110 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028911C; return;
                } else {
                    cur_pc = 0x80289118;
                }
            }
            0x80289118 => {
                cyc += 2;
                n.r[16] = 0x7FFu64;
                n.cycles = cyc; n.pc = 0x8028911C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028911c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028911C => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[8] = n.r[16] & 0xFFFu64;
                n.r[14] = ((n.r[8] as u32) << 12) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x16)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[15] = ((n.r[10] as i32) >> 4) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80289144;
                } else {
                    cur_pc = 0x8028913C;
                }
            }
            0x8028913C => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 4) as i64 as u64;
                cur_pc = 0x80289144;
            }
            0x80289144 => {
                cyc += 4;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[11] as i32, n.r[15] as i32);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x80289158;
                } else {
                    cur_pc = 0x80289154;
                }
            }
            0x80289154 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80289154); return;
            }
            0x80289158 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289170; return;
                } else {
                    cur_pc = 0x80289164;
                }
            }
            0x80289164 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289170; return;
                } else {
                    cur_pc = 0x8028916C;
                }
            }
            0x8028916C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8028916C); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289170(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289170 => {
                cyc += 33;
                n.r[1] = 0x7000000u64;
                n.r[24] = n.lo;
                n.r[25] = n.r[24] & 0xFFFu64;
                n.r[9] = n.r[14] | n.r[1];
                n.r[12] = n.r[9] | n.r[25];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[14] as u32);
                n.r[15] = n.r8((n.r[25] as u32).wrapping_add(0x16)) as u64;
                n.r[12] = n.r8((n.r[25] as u32).wrapping_add(0x21)) as u64;
                n.r[25] = 0x80000u64;
                n.r[24] = ((n.r[15] as i32) >> 1) as i64 as u64;
                n.r[13] = n.r[12] & 0x7u64;
                n.r[10] = ((n.r[13] as u32) << 21) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as i32) >> 3) as i64 as u64;
                n.r[11] = n.r[10] | n.r[1];
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802891F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802891f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802891F0 => {
                cyc += 29;
                n.r[9] = n.r[14] & 0x1FFu64;
                n.r[12] = ((n.r[9] as u32) << 9) as i32 as i64 as u64;
                n.r[13] = n.r[11] | n.r[12];
                n.w32(n.r[10] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x200u64;
                n.r[14] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x16)) as u64;
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x17)) as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r[10] & 0xFFFu64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 12) as i32 as i64 as u64;
                n.r[9] = n.r[14] & 0xFFFu64;
                n.r[12] = n.r[15] | n.r[9];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289B28; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80289264; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289264(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289264 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[10] as u32);
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = 0xFFFFFFFFFD000000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[8] = n.r[24] & 0x7u64;
                n.r[14] = ((n.r[8] as u32) << 21) as i32 as i64 as u64;
                n.r[15] = n.r[14] | n.r[1];
                n.r[1] = 0x100000u64;
                n.r[9] = n.r[15] | n.r[1];
                n.w32(n.r[12] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[11] as u32);
                n.r[14] = n.r8((n.r[8] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x7u64;
                n.r[9] = ((n.r[15] as u32) << 21) as i32 as i64 as u64;
                n.r[12] = n.r[9] | n.r[1];
                n.cycles = cyc; n.pc = 0x802892E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802892e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802892E4 => {
                cyc += 33;
                n.r[1] = 0x100000u64;
                n.r[13] = n.r[12] | n.r[1];
                n.w32(n.r[10] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[25] = 0x7080000u64;
                n.r[25] = n.r[25] | 0x200u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE6000000u64;
                n.r[10] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x16)) as u64;
                n.r[8] = n.r8((n.r[11] as u32).wrapping_add(0x17)) as u64;
                n.multu(n.r[24] as u32, n.r[8] as u32);
                n.r[14] = n.lo;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as i32) >> 1) as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x80289364;
            }
            0x80289364 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80289378;
                } else {
                    cur_pc = 0x80289370;
                }
            }
            0x80289370 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028937C; return;
                } else {
                    cur_pc = 0x80289378;
                }
            }
            0x80289378 => {
                cyc += 2;
                n.r[18] = 0x7FFu64;
                n.cycles = cyc; n.pc = 0x8028937C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028937c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028937C => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x16)) as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[25] = ((n.r[10] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80289398;
                } else {
                    cur_pc = 0x80289390;
                }
            }
            0x80289390 => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80289398;
            }
            0x80289398 => {
                cyc += 2;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802893A8;
                } else {
                    cur_pc = 0x802893A0;
                }
            }
            0x802893A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802893C8;
                } else {
                    cur_pc = 0x802893A8;
                }
            }
            0x802893A8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[17] = n.r8((n.r[11] as u32).wrapping_add(0x16)) as u64;
                let b_taken = (n.r[17] as i64) >= 0;
                n.r[24] = ((n.r[17] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802893C4;
                } else {
                    cur_pc = 0x802893BC;
                }
            }
            0x802893BC => {
                cyc += 3;
                n.r[1] = ((n.r[17] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802893C4;
            }
            0x802893C4 => {
                cyc += 2;
                n.r[17] = n.r[24];
                cur_pc = 0x802893C8;
            }
            0x802893C8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[8] as u32).wrapping_add(0x16)) as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[15] = ((n.r[14] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802893E4;
                } else {
                    cur_pc = 0x802893DC;
                }
            }
            0x802893DC => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802893E4;
            }
            0x802893E4 => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802893F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802893EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802893ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802893EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80289414;
                } else {
                    cur_pc = 0x802893F4;
                }
            }
            0x802893F4 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[9] as u32).wrapping_add(0x16)) as u64;
                let b_taken = (n.r[16] as i64) >= 0;
                n.r[12] = ((n.r[16] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80289410;
                } else {
                    cur_pc = 0x80289408;
                }
            }
            0x80289408 => {
                cyc += 3;
                n.r[1] = ((n.r[16] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80289410;
            }
            0x80289410 => {
                cyc += 2;
                n.r[16] = n.r[12];
                cur_pc = 0x80289414;
            }
            0x80289414 => {
                cyc += 4;
                n.r[13] = ((n.r[17] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[16] as i32);
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x80289428;
                } else {
                    cur_pc = 0x80289424;
                }
            }
            0x80289424 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80289424); return;
            }
            0x80289428 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[16] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289440; return;
                } else {
                    cur_pc = 0x80289434;
                }
            }
            0x80289434 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289440; return;
                } else {
                    cur_pc = 0x8028943C;
                }
            }
            0x8028943C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8028943C); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289440(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289440 => {
                cyc += 33;
                n.r[11] = n.r[18] & 0xFFFu64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[10] = n.lo;
                n.r[25] = n.r[10] & 0xFFFu64;
                n.r[8] = n.r[24] | n.r[1];
                n.r[14] = n.r[25] | n.r[8];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[12] as u32);
                n.w32(n.r[10] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                n.r[14] = n.r8((n.r[8] as u32).wrapping_add(0x21)) as u64;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x16)) as u64;
                n.r[15] = n.r[14] & 0x7u64;
                n.r[9] = ((n.r[15] as u32) << 21) as i32 as i64 as u64;
                n.r[12] = n.r[9] | n.r[1];
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as i32) >> 3) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802894C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802894c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802894C0 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0x1FFu64;
                n.r[1] = 0x80000u64;
                n.r[13] = n.r[12] | n.r[1];
                n.r[14] = ((n.r[25] as u32) << 9) as i32 as i64 as u64;
                n.r[15] = n.r[13] | n.r[14];
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = 0x80000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF2000000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[11] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x16)) as u64;
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x17)) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r[9] & 0xFFFu64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 12) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0xFFFu64;
                n.r[14] = n.r[8] | n.r[25];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289B28; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80289544; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289544(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289544 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[9] as u32);
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = 0xFFFFFFFFFD000000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[11] = n.r[10] & 0x7u64;
                n.r[24] = ((n.r[11] as u32) << 21) as i32 as i64 as u64;
                n.r[8] = n.r[24] | n.r[1];
                n.r[1] = 0x100000u64;
                n.r[25] = n.r[8] | n.r[1];
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[13] as u32);
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[8] = n.r[24] & 0x7u64;
                n.r[25] = ((n.r[8] as u32) << 21) as i32 as i64 as u64;
                n.r[14] = n.r[25] | n.r[1];
                n.cycles = cyc; n.pc = 0x802895C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802895c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802895C4 => {
                cyc += 33;
                n.r[1] = 0x100000u64;
                n.r[15] = n.r[14] | n.r[1];
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = 0x7080000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE6000000u64;
                n.r[9] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[11] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[15] as u32);
                n.w32(n.r[12] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x16)) as u64;
                n.r[11] = n.r8((n.r[13] as u32).wrapping_add(0x17)) as u64;
                n.multu(n.r[10] as u32, n.r[11] as u32);
                n.r[24] = n.lo;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80289650;
                } else {
                    cur_pc = 0x80289648;
                }
            }
            0x80289648 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = n.r[8];
                if b_taken {
                    cur_pc = 0x80289654;
                } else {
                    cur_pc = 0x80289650;
                }
            }
            0x80289650 => {
                cyc += 2;
                n.r[18] = 0x7FFu64;
                cur_pc = 0x80289654;
            }
            0x80289654 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x16)) as u64;
                n.r[15] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[9] = ((n.r[15] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289674; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028966C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028966c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028966C => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80289674;
            }
            0x80289674 => {
                cyc += 2;
                let b_taken = (n.r[9] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80289684;
                } else {
                    cur_pc = 0x8028967C;
                }
            }
            0x8028967C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802896AC;
                } else {
                    cur_pc = 0x80289684;
                }
            }
            0x80289684 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[17] = n.r8((n.r[12] as u32).wrapping_add(0x16)) as u64;
                n.r[13] = ((n.r[17] as u32) << 1) as i32 as i64 as u64;
                n.r[17] = n.r[13];
                let b_taken = (n.r[17] as i64) >= 0;
                n.r[10] = ((n.r[17] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802896A8;
                } else {
                    cur_pc = 0x802896A0;
                }
            }
            0x802896A0 => {
                cyc += 3;
                n.r[1] = ((n.r[17] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802896A8;
            }
            0x802896A8 => {
                cyc += 2;
                n.r[17] = n.r[10];
                cur_pc = 0x802896AC;
            }
            0x802896AC => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x16)) as u64;
                n.r[8] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[25] = ((n.r[8] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802896CC;
                } else {
                    cur_pc = 0x802896C4;
                }
            }
            0x802896C4 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802896CC;
            }
            0x802896CC => {
                cyc += 2;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802896DC; return;
                } else {
                    cur_pc = 0x802896D4;
                }
            }
            0x802896D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289704; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802896DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802896dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802896DC => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[14] as u32).wrapping_add(0x16)) as u64;
                n.r[15] = ((n.r[16] as u32) << 1) as i32 as i64 as u64;
                n.r[16] = n.r[15];
                let b_taken = (n.r[16] as i64) >= 0;
                n.r[9] = ((n.r[16] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80289700;
                } else {
                    cur_pc = 0x802896F8;
                }
            }
            0x802896F8 => {
                cyc += 3;
                n.r[1] = ((n.r[16] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80289700;
            }
            0x80289700 => {
                cyc += 2;
                n.r[16] = n.r[9];
                cur_pc = 0x80289704;
            }
            0x80289704 => {
                cyc += 4;
                n.r[12] = ((n.r[17] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[12] as i32, n.r[16] as i32);
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x80289718;
                } else {
                    cur_pc = 0x80289714;
                }
            }
            0x80289714 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80289714); return;
            }
            0x80289718 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[16] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289730; return;
                } else {
                    cur_pc = 0x80289724;
                }
            }
            0x80289724 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289730; return;
                } else {
                    cur_pc = 0x8028972C;
                }
            }
            0x8028972C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8028972C); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289730(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289730 => {
                cyc += 33;
                n.r[11] = n.r[18] & 0xFFFu64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[13] = n.lo;
                n.r[10] = n.r[13] & 0xFFFu64;
                n.r[8] = n.r[24] | n.r[1];
                n.r[25] = n.r[10] | n.r[8];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[9] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[24] as u32);
                n.r[25] = n.r8((n.r[8] as u32).wrapping_add(0x21)) as u64;
                n.r[13] = n.r8((n.r[8] as u32).wrapping_add(0x16)) as u64;
                n.r[8] = 0x80000u64;
                n.r[14] = n.r[25] & 0x7u64;
                n.r[15] = ((n.r[14] as u32) << 21) as i32 as i64 as u64;
                n.r[9] = n.r[15] | n.r[1];
                n.r[11] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802897B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802897b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802897B0 => {
                cyc += 33;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[1] = 0x100000u64;
                n.r[12] = n.r[9] | n.r[1];
                n.r[10] = ((n.r[24] as i32) >> 3) as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = n.r[10] & 0x1FFu64;
                n.r[14] = ((n.r[25] as u32) << 9) as i32 as i64 as u64;
                n.r[15] = n.r[12] | n.r[14];
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x200u64;
                n.r[10] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x16)) as u64;
                n.r[11] = n.r8((n.r[12] as u32).wrapping_add(0x17)) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r[9] & 0xFFFu64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32) << 12) as i32 as i64 as u64;
                n.r[25] = n.r[10] & 0xFFFu64;
                n.r[14] = n.r[13] | n.r[25];
                cur_pc = 0x80289830;
            }
            0x80289830 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289B28; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80289838; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289838(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289838 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[9] as u32);
                n.r[11] = n.r8((n.r[12] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = 0xFFFFFFFFFD000000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = n.r[11] & 0x7u64;
                n.r[10] = ((n.r[24] as u32) << 21) as i32 as i64 as u64;
                n.r[13] = n.r[10] | n.r[1];
                n.r[1] = 0x180000u64;
                n.r[25] = n.r[13] | n.r[1];
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.r[10] = n.r8((n.r[24] as u32).wrapping_add(0x21)) as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = n.r[10] & 0x7u64;
                n.r[25] = ((n.r[13] as u32) << 21) as i32 as i64 as u64;
                n.r[14] = n.r[25] | n.r[1];
                n.cycles = cyc; n.pc = 0x802898B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802898b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802898B8 => {
                cyc += 33;
                n.r[1] = 0x180000u64;
                n.r[15] = n.r[14] | n.r[1];
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = 0x7080000u64;
                n.r[8] = n.r[8] | 0x200u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE6000000u64;
                n.r[9] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[24] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[12] as u32).wrapping_add(0x16)) as u64;
                n.r[24] = n.r8((n.r[12] as u32).wrapping_add(0x17)) as u64;
                n.multu(n.r[11] as u32, n.r[24] as u32);
                n.r[10] = n.lo;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (2047i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80289944;
                } else {
                    cur_pc = 0x8028993C;
                }
            }
            0x8028993C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = n.r[13];
                if b_taken {
                    cur_pc = 0x80289948;
                } else {
                    cur_pc = 0x80289944;
                }
            }
            0x80289944 => {
                cyc += 2;
                n.r[18] = 0x7FFu64;
                cur_pc = 0x80289948;
            }
            0x80289948 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x16)) as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[9] = ((n.r[15] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289968; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80289960; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289960(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289960 => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x80289968;
            }
            0x80289968 => {
                cyc += 2;
                let b_taken = (n.r[9] as i64) > 0;
                if b_taken {
                    cur_pc = 0x80289978;
                } else {
                    cur_pc = 0x80289970;
                }
            }
            0x80289970 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802899A0;
                } else {
                    cur_pc = 0x80289978;
                }
            }
            0x80289978 => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[17] = n.r8((n.r[8] as u32).wrapping_add(0x16)) as u64;
                n.r[12] = ((n.r[17] as u32) << 2) as i32 as i64 as u64;
                n.r[17] = n.r[12];
                let b_taken = (n.r[17] as i64) >= 0;
                n.r[11] = ((n.r[17] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8028999C;
                } else {
                    cur_pc = 0x80289994;
                }
            }
            0x80289994 => {
                cyc += 3;
                n.r[1] = ((n.r[17] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x8028999C;
            }
            0x8028999C => {
                cyc += 2;
                n.r[17] = n.r[11];
                cur_pc = 0x802899A0;
            }
            0x802899A0 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[24] as u32).wrapping_add(0x16)) as u64;
                n.r[13] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[25] = ((n.r[13] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802899C0;
                } else {
                    cur_pc = 0x802899B8;
                }
            }
            0x802899B8 => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802899C0;
            }
            0x802899C0 => {
                cyc += 2;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802899D0; return;
                } else {
                    cur_pc = 0x802899C8;
                }
            }
            0x802899C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802899F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802899D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802899d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802899D0 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[14] as u32).wrapping_add(0x16)) as u64;
                n.r[15] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = n.r[15];
                let b_taken = (n.r[16] as i64) >= 0;
                n.r[9] = ((n.r[16] as i32) >> 3) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802899F4;
                } else {
                    cur_pc = 0x802899EC;
                }
            }
            0x802899EC => {
                cyc += 3;
                n.r[1] = ((n.r[16] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 3) as i64 as u64;
                cur_pc = 0x802899F4;
            }
            0x802899F4 => {
                cyc += 2;
                n.r[16] = n.r[9];
                cur_pc = 0x802899F8;
            }
            0x802899F8 => {
                cyc += 4;
                n.r[8] = ((n.r[17] as u32).wrapping_add(0x7FF)) as i32 as i64 as u64;
                n.div(n.r[8] as i32, n.r[16] as i32);
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x80289A0C;
                } else {
                    cur_pc = 0x80289A08;
                }
            }
            0x80289A08 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80289A08); return;
            }
            0x80289A0C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[16] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289A24; return;
                } else {
                    cur_pc = 0x80289A18;
                }
            }
            0x80289A18 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289A24; return;
                } else {
                    cur_pc = 0x80289A20;
                }
            }
            0x80289A20 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80289A20); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289a24(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289A24 => {
                cyc += 33;
                n.r[24] = n.r[18] & 0xFFFu64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[12] = n.lo;
                n.r[11] = n.r[12] & 0xFFFu64;
                n.r[13] = n.r[10] | n.r[1];
                n.r[25] = n.r[11] | n.r[13];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[10] as u32);
                n.r[25] = n.r8((n.r[13] as u32).wrapping_add(0x21)) as u64;
                n.r[12] = n.r8((n.r[13] as u32).wrapping_add(0x16)) as u64;
                n.r[13] = 0x80000u64;
                n.r[14] = n.r[25] & 0x7u64;
                n.r[15] = ((n.r[14] as u32) << 21) as i32 as i64 as u64;
                n.r[9] = n.r[15] | n.r[1];
                n.r[24] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80289AA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289aa4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289AA4 => {
                cyc += 33;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[1] = 0x180000u64;
                n.r[8] = n.r[9] | n.r[1];
                n.r[11] = ((n.r[10] as i32) >> 3) as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = n.r[11] & 0x1FFu64;
                n.r[14] = ((n.r[25] as u32) << 9) as i32 as i64 as u64;
                n.r[15] = n.r[8] | n.r[14];
                n.w32(n.r[9] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x200u64;
                n.r[11] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[10] as u32);
                n.w32(n.r[25] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[8] as u32).wrapping_add(0x16)) as u64;
                n.r[24] = n.r8((n.r[8] as u32).wrapping_add(0x17)) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r[9] & 0xFFFu64;
                n.r[12] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[25] = n.r[11] & 0xFFFu64;
                n.r[14] = n.r[12] | n.r[25];
                cur_pc = 0x80289B24;
            }
            0x80289B24 => {
                cyc += 2;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80289B28; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289b28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289B28 => {
                cyc += 23;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[6] as i32) >> 11) as i64 as u64;
                n.r[13] = ((n.r[5] as i32) >> 11) as i64 as u64;
                n.r[9] = ((n.r[4] as i32) >> 11) as i64 as u64;
                n.r[4] = n.r[9];
                n.r[5] = n.r[13];
                n.r[6] = n.r[8];
                n.r[31] = 0xFFFFFFFF80289B84u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            0x80289B84 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x270), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x270)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289B9C; return;
                } else {
                    cur_pc = 0x80289B94;
                }
            }
            0x80289B94 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x270), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80289B9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289b9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289B9C => {
                cyc += 17;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x13C0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as i32) >> 11) as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x270)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.div(n.r[12] as i32, n.r[14] as i32);
                n.w32((n.r[29] as u32).wrapping_add(0x26C), n.r[25] as u32);
                n.r[15] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x26C), n.r[12] as u32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x80289BE4;
                } else {
                    cur_pc = 0x80289BE0;
                }
            }
            0x80289BE0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80289BE0); return;
            }
            0x80289BE4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[14] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x80289BFC;
                } else {
                    cur_pc = 0x80289BF0;
                }
            }
            0x80289BF0 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80289BFC;
                } else {
                    cur_pc = 0x80289BF8;
                }
            }
            0x80289BF8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x80289BF8); return;
            }
            0x80289BFC => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x264), n.r[15] as u32);
                let b_taken = (n.r[15] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x80289C14;
                } else {
                    cur_pc = 0x80289C08;
                }
            }
            0x80289C08 => {
                cyc += 3;
                n.r[9] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x260), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80289C1C;
                } else {
                    cur_pc = 0x80289C14;
                }
            }
            0x80289C14 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x260), n.r[13] as u32);
                cur_pc = 0x80289C1C;
            }
            0x80289C1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80289C24u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x260)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x80289C24 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x264)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x268), n.r[2] as u32);
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80289C40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80289C34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289c34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289C34 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                n.r[8] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x268), n.r[8] as u32);
                cur_pc = 0x80289C40;
            }
            0x80289C40 => {
                cyc += 21;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x268)) as i32 as i64 as u64;
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[11] as u32);
                n.fpu_mtc1(10, 0u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_w(32, 6, 4);
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3450));
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x2B4)) as i32 as i64 as u64;
                n.r[6] = 0x3F800000u64;
                n.r[7] = 0x0u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(3, 16, 8, 10);
                n.fpu_mtc1(8, 0u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(2, 4, 16, 18);
                n.fpu_d(32, 6, 4, 0);
                n.r[5] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF80289C94u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289c94(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289C94 => {
                cyc += 21;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x4452)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x3448));
                n.fpu_mtc1(10, n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x3440));
                n.fpu_w(32, 16, 10);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(3, 6, 18, 4);
                n.fpu_mtc1(18, 0u32);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(2, 10, 6, 8);
                n.fpu_d(32, 16, 10, 0);
                n.r[5] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF80289CE8u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x80289CE8 => {
                cyc += 5;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x2B4)) as i32 as i64 as u64;
                n.r[4] = n.r[12];
                n.r[6] = n.r[12];
                n.r[31] = 0xFFFFFFFF80289CFCu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289cfc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289CFC => {
                cyc += 27;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEC38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[24] as u32);
                n.r[10] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.fpu_mtc1(16, n.r[10] as u32);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 16);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(3, 10, 6, 8);
                n.fpu_mtc1(8, n.r[8] as u32);
                n.fpu_s(3, 6, 18, 4);
                n.r[5] = n.fpu_mfc1(10);
                n.fpu_w(32, 10, 8);
                n.fpu_s(3, 18, 10, 16);
                n.r[6] = n.fpu_mfc1(6);
                n.r[7] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF80289D68u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            0x80289D68 => {
                cyc += 5;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x2B4)) as i32 as i64 as u64;
                n.r[4] = n.r[11];
                n.r[6] = n.r[11];
                n.r[31] = 0xFFFFFFFF80289D7Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x274)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289d7c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289D7C => {
                cyc += 14;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x307)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 7) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFF278)) as i32 as i64 as u64;
                n.r[5] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80289DB4u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x2B4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x80289DB4 => {
                cyc += 21;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[8] = 0x1040000u64;
                n.r[8] = n.r[8] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[13] as u32);
                n.w32(n.r[11] as u32, n.r[8] as u32);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x307)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 7) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFF278)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80289E08u64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289e08(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289E08 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = 0x4300000u64;
                n.r[11] = n.r[11] | 0x40u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDA80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF80289E3Cu64;
                n.w32(n.r[25] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289e3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289E3C => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.r[10] = 0xA14u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = 0x141Eu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[11] as u32);
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F4), n.r[24] as u32);
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2F8)) as i32 as i64 as u64;
                cur_pc = 0x80289EBC;
            }
            0x80289EBC => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2F8), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80288F80; return;
                } else {
                    cur_pc = 0x80289ED0;
                }
            }
            0x80289ED0 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2F4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80289EDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289edc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289EDC => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80289EF4 => {
                cyc += 2;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                cur_pc = 0x80289EF8;
            }
            0x80289EF8 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB6000000u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = 0x205u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB9000000u64;
                n.r[14] = n.r[14] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                cur_pc = 0x80289F74;
            }
            0x80289F74 => {
                cyc += 2;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80289F78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80289f78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80289F78 => {
                cyc += 16;
                n.r[24] = 0x500000u64;
                n.r[24] = n.r[24] | 0x4A50u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x13D0)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[8] as u32).wrapping_add(0x21)) as u64;
                let b_taken = n.r[5] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x80289FD0;
                } else {
                    cur_pc = 0x80289FB8;
                }
            }
            0x80289FB8 => {
                cyc += 2;
                let b_taken = n.r[5] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A004; return;
                } else {
                    cur_pc = 0x80289FC0;
                }
            }
            0x80289FC0 => {
                cyc += 2;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A038; return;
                } else {
                    cur_pc = 0x80289FC8;
                }
            }
            0x80289FC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A064; return;
                } else {
                    cur_pc = 0x80289FD0;
                }
            }
            0x80289FD0 => {
                cyc += 13;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFC120000u64;
                n.r[11] = n.r[11] | 0x1824u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFF330000u64;
                n.r[13] = n.r[13] | 0xFFFFu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A064; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A004; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

