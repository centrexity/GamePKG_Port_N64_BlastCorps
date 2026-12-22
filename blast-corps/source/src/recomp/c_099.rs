// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802AC818 {
            if v_pc < 0x802AC454 {
                if v_pc < 0x802AC1EC {
                    if v_pc >= 0x802AC004 && v_pc <= 0x802AC094 { f_802ac004(n); }
                    else                     if v_pc >= 0x802AC0A0 && v_pc <= 0x802AC144 { f_802ac0a0(n); }
                    else                     if v_pc >= 0x802AC14C && v_pc <= 0x802AC1E4 { f_802ac14c(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x802AC1EC && v_pc <= 0x802AC284 { f_802ac1ec(n); }
                    else                     if v_pc >= 0x802AC294 && v_pc <= 0x802AC314 { f_802ac294(n); }
                    else                     if v_pc >= 0x802AC328 && v_pc <= 0x802AC3A8 { f_802ac328(n); }
                    else                     if v_pc >= 0x802AC3B8 && v_pc <= 0x802AC440 { f_802ac3b8(n); }
                    else { n.on_uncompiled(); return; }
                }
            } else {
                if v_pc < 0x802AC61C {
                    if v_pc >= 0x802AC454 && v_pc <= 0x802AC4B0 { f_802ac454(n); }
                    else                     if v_pc >= 0x802AC4C4 && v_pc <= 0x802AC514 { f_802ac4c4(n); }
                    else                     if v_pc >= 0x802AC544 && v_pc <= 0x802AC5C4 { f_802ac544(n); }
                    else                     if v_pc >= 0x802AC5EC && v_pc <= 0x802AC5EC { f_802ac5ec(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x802AC61C && v_pc <= 0x802AC61C { f_802ac61c(n); }
                    else                     if v_pc >= 0x802AC69C && v_pc <= 0x802AC6CC { f_802ac69c(n); }
                    else                     if v_pc >= 0x802AC6FC && v_pc <= 0x802AC6FC { f_802ac6fc(n); }
                    else                     if v_pc >= 0x802AC77C && v_pc <= 0x802AC800 { f_802ac77c(n); }
                    else { n.on_uncompiled(); return; }
                }
            }
        } else {
            if v_pc < 0x802ACC04 {
                if v_pc < 0x802AC9CC {
                    if v_pc >= 0x802AC818 && v_pc <= 0x802AC878 { f_802ac818(n); }
                    else                     if v_pc >= 0x802AC890 && v_pc <= 0x802AC890 { f_802ac890(n); }
                    else                     if v_pc >= 0x802AC8CC && v_pc <= 0x802AC8CC { f_802ac8cc(n); }
                    else                     if v_pc >= 0x802AC94C && v_pc <= 0x802AC94C { f_802ac94c(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x802AC9CC && v_pc <= 0x802ACA4C { f_802ac9cc(n); }
                    else                     if v_pc >= 0x802ACA60 && v_pc <= 0x802ACAE4 { f_802aca60(n); }
                    else                     if v_pc >= 0x802ACAEC && v_pc <= 0x802ACB70 { f_802acaec(n); }
                    else                     if v_pc >= 0x802ACB78 && v_pc <= 0x802ACBFC { f_802acb78(n); }
                    else { n.on_uncompiled(); return; }
                }
            } else {
                if v_pc < 0x802ACE38 {
                    if v_pc >= 0x802ACC04 && v_pc <= 0x802ACC04 { f_802acc04(n); }
                    else                     if v_pc >= 0x802ACC68 && v_pc <= 0x802ACCEC { f_802acc68(n); }
                    else                     if v_pc >= 0x802ACCF8 && v_pc <= 0x802ACD7C { f_802accf8(n); }
                    else                     if v_pc >= 0x802ACD88 && v_pc <= 0x802ACDDC { f_802acd88(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x802ACE38 && v_pc <= 0x802ACED0 { f_802ace38(n); }
                    else                     if v_pc >= 0x802ACEDC && v_pc <= 0x802ACF84 { f_802acedc(n); }
                    else                     if v_pc >= 0x802ACF88 && v_pc <= 0x802AD81C { f_802acf88(n); }
                    else                     if v_pc >= 0x802AD838 && v_pc <= 0x802AD868 { f_802ad838(n); }
                    else { n.on_uncompiled(); return; }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802AC004 || nxt > 0x802AD868 { return; }
    }
}

pub fn f_802ac004(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC004 => {
                cyc += 19;
                n.r[17] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[18] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[19] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[20] = n.r16((n.r[15] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[21] = n.r16((n.r[15] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[22] = n.r16((n.r[15] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[23] = n.r16((n.r[15] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[17] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32) << 5) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32) << 5) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32) << 5) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32) << 5) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AC050u64;
                n.r[25] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA5E0; return;
            }
            0x802AC050 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC0A0; return;
                } else {
                    cur_pc = 0x802AC058;
                }
            }
            0x802AC058 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AC060u64;
                n.cycles = cyc; n.pc = 0x802AA460; return;
            }
            0x802AC060 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC0A0; return;
                } else {
                    cur_pc = 0x802AC068;
                }
            }
            0x802AC068 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AC070u64;
                n.cycles = cyc; n.pc = 0x802AA2E4; return;
            }
            0x802AC070 => {
                cyc += 3;
                n.r[4] = ((n.r[10] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC0A0; return;
                } else {
                    cur_pc = 0x802AC07C;
                }
            }
            0x802AC07C => {
                cyc += 2;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802AC088;
                } else {
                    cur_pc = 0x802AC084;
                }
            }
            0x802AC084 => {
                cyc += 2;
                n.r[4] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AC088;
            }
            0x802AC088 => {
                cyc += 3;
                n.r[1] = if n.r[3] < n.r[4] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC0A0; return;
                } else {
                    cur_pc = 0x802AC094;
                }
            }
            0x802AC094 => {
                cyc += 4;
                n.r[5] = 0x1u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4408), n.r[2] as u32);
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x802AC0A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac0a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC0A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ABFF0; return;
                } else {
                    cur_pc = 0x802AC0A8;
                }
            }
            0x802AC0A8 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AC0BC => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[3] = 0x5F50000u64;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[30] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[3] = n.r[3] | 0xE0FFu64;
                n.r[5] = 0x0u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x250C)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[30] as u32).wrapping_sub(0x2508)) as i32 as i64 as u64;
                cur_pc = 0x802AC0E0;
            }
            0x802AC0E0 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[30];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC184; return;
                } else {
                    cur_pc = 0x802AC0E8;
                }
            }
            0x802AC0E8 => {
                cyc += 19;
                n.r[17] = n.r16(n.r[15] as u32) as i16 as i64 as u64;
                n.r[18] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[19] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[20] = n.r16((n.r[15] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[21] = n.r16((n.r[15] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[22] = n.r16((n.r[15] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[23] = n.r16((n.r[15] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[17] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32) << 5) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32) << 5) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32) << 5) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32) << 5) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AC134u64;
                n.r[25] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA5E0; return;
            }
            0x802AC134 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC17C; return;
                } else {
                    cur_pc = 0x802AC13C;
                }
            }
            0x802AC13C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AC144u64;
                n.cycles = cyc; n.pc = 0x802AA460; return;
            }
            0x802AC144 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC17C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AC14C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac14c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC14C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AC154u64;
                n.cycles = cyc; n.pc = 0x802AA2E4; return;
            }
            0x802AC154 => {
                cyc += 3;
                n.r[4] = ((n.r[10] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802AC164;
                } else {
                    cur_pc = 0x802AC160;
                }
            }
            0x802AC160 => {
                cyc += 2;
                n.r[4] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AC164;
            }
            0x802AC164 => {
                cyc += 3;
                n.r[1] = if n.r[3] < n.r[4] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    cur_pc = 0x802AC17C;
                } else {
                    cur_pc = 0x802AC170;
                }
            }
            0x802AC170 => {
                cyc += 4;
                n.r[5] = 0x1u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4404), n.r[2] as u32);
                n.r[3] = n.r[4];
                cur_pc = 0x802AC17C;
            }
            0x802AC17C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC0E0; return;
                } else {
                    cur_pc = 0x802AC184;
                }
            }
            0x802AC184 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AC1A0 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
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
                n.r[4] = ((n.r[4] as u32) << 5) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                cur_pc = 0x802AC1E4;
            }
            0x802AC1E4 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC250; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AC1EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac1ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC1EC => {
                cyc += 3;
                n.r[6] = n.r8((n.r[2] as u32).wrapping_add(0xEA)) as u64;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    cur_pc = 0x802AC248;
                } else {
                    cur_pc = 0x802AC1F8;
                }
            }
            0x802AC1F8 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x920)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[2] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802AC220u64;
                n.r[13] = n.r32((n.r[2] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802AC220 => {
                cyc += 3;
                n.r[1] = if (n.r[17] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802AC248;
                } else {
                    cur_pc = 0x802AC22C;
                }
            }
            0x802AC22C => {
                cyc += 7;
                n.r[14] = 0x10000u64;
                n.r[11] = ((n.r[11] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 11) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x86A0u64;
                n.r[31] = 0xFFFFFFFF802AC248u64;
                n.r[5] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802C18D4; return;
            }
            0x802AC248 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC1E4; return;
                } else {
                    cur_pc = 0x802AC250;
                }
            }
            0x802AC250 => {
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
            0x802AC284 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802AC294u64;
                n.cycles = cyc; n.pc = 0x802AC3B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac294(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC294 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AC2A4 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                cur_pc = 0x802AC2AC;
            }
            0x802AC2AC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x40u64;
                let b_taken = n.r[10] != n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC3A8; return;
                } else {
                    cur_pc = 0x802AC2BC;
                }
            }
            0x802AC2BC => {
                cyc += 5;
                n.r[6] = 0x1u64;
                n.r[7] = 0x0u64;
                n.r[9] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AC2D0u64;
                n.r[11] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802AC2D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802AC2D8u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802AC2D8 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x3960)) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3910)) as i32 as i64 as u64;
                let b_taken = n.r[3] == n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC3A8; return;
                } else {
                    cur_pc = 0x802AC2F0;
                }
            }
            0x802AC2F0 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x1B38)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x802AC310;
                } else {
                    cur_pc = 0x802AC300;
                }
            }
            0x802AC300 => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x18C8), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC3A8; return;
                } else {
                    cur_pc = 0x802AC310;
                }
            }
            0x802AC310 => {
                cyc += 2;
                n.r[4] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x802AC314;
            }
            0x802AC314 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x3Du64;
                n.r[31] = 0xFFFFFFFF802AC328u64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac328(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC328 => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3910)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x3960)) as i32 as i64 as u64;
                cur_pc = 0x802AC33C;
            }
            0x802AC33C => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[4];
                if b_taken {
                    cur_pc = 0x802AC3A8;
                } else {
                    cur_pc = 0x802AC344;
                }
            }
            0x802AC344 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.r[2] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[8] = 0xBB80u64;
                n.w32((n.r[2] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.r[6] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.r[6] = 0xBB80u64;
                n.w32((n.r[2] as u32).wrapping_add(0x10), n.r[6] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AC390u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BD99C; return;
            }
            0x802AC390 => {
                cyc += 6;
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AC33C; return; }
                    cur_pc = 0x802AC33C;
                } else {
                    cur_pc = 0x802AC3A8;
                }
            }
            0x802AC3A8 => {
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

pub fn f_802ac3b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC3B8 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[10]);
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x17u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[10] != n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[28]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC4B0; return;
                } else {
                    cur_pc = 0x802AC3D8;
                }
            }
            0x802AC3D8 => {
                cyc += 6;
                n.r[11] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[1] = 0x10000u64;
                n.r[1] = n.r[1] | 0x5181u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802AC404;
                } else {
                    cur_pc = 0x802AC3F0;
                }
            }
            0x802AC3F0 => {
                cyc += 6;
                n.r[11] = 0x2BC0u64;
                n.w32(n.r[2] as u32, n.r[11] as u32);
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[12] as u8);
                cur_pc = 0x802AC404;
            }
            0x802AC404 => {
                cyc += 3;
                n.r[1] = if (n.r[11] as i64) < (9601i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802AC428;
                } else {
                    cur_pc = 0x802AC410;
                }
            }
            0x802AC410 => {
                cyc += 7;
                n.r[11] = 0x10000u64;
                n.r[11] = n.r[11] | 0x4B40u64;
                n.w32(n.r[2] as u32, n.r[11] as u32);
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[12] as u8);
                cur_pc = 0x802AC428;
            }
            0x802AC428 => {
                cyc += 6;
                n.r[11] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[1] = 0x10000u64;
                n.r[1] = n.r[1] | 0x3881u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC454; return;
                } else {
                    cur_pc = 0x802AC440;
                }
            }
            0x802AC440 => {
                cyc += 6;
                n.r[11] = 0x44C0u64;
                n.w32(n.r[4] as u32, n.r[11] as u32);
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[12] as u8);
                n.cycles = cyc; n.pc = 0x802AC454; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac454(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC454 => {
                cyc += 3;
                n.r[1] = if (n.r[11] as i64) < (16001i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802AC478;
                } else {
                    cur_pc = 0x802AC460;
                }
            }
            0x802AC460 => {
                cyc += 7;
                n.r[11] = 0x10000u64;
                n.r[11] = n.r[11] | 0x3240u64;
                n.w32(n.r[4] as u32, n.r[11] as u32);
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[12] as u8);
                cur_pc = 0x802AC478;
            }
            0x802AC478 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4412)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802AC4B0;
                } else {
                    cur_pc = 0x802AC488;
                }
            }
            0x802AC488 => {
                cyc += 3;
                n.r[6] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0xF0000u64;
                cur_pc = 0x802AC490;
            }
            0x802AC490 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x4240u64;
                n.r[7] = 0x13u64;
                n.r[31] = 0xFFFFFFFF802AC4ACu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802AC6FC; return;
            }
            0x802AC4AC => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                cur_pc = 0x802AC4B0;
            }
            0x802AC4B0 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac4c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC4C4 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[17] = n.r[6];
                n.r[19] = n.r[7];
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = n.r[4];
                n.r[31] = 0xFFFFFFFF802AC514u64;
                n.r[9] = n.r[5];
                n.cycles = cyc; n.pc = 0x802AA460; return;
            }
            0x802AC514 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac544(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC544 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2A5C)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x8488u64;
                n.r[11] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.r[16] = 0x0u64;
                n.r[17] = 0x0u64;
                n.r[18] = 0x0u64;
                n.r[19] = 0x0u64;
                n.r[20] = 0x0u64;
                n.r[21] = 0x0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[21] = n.r[21];
                n.r[20] = n.r[20];
                n.r[19] = n.r[19];
                n.r[18] = n.r[18];
                n.r[17] = n.r[17];
                n.r[16] = n.r[16];
                cur_pc = 0x802AC5C4;
            }
            0x802AC5C4 => {
                cyc += 10;
                n.r[15] = n.r[15];
                n.r[14] = n.r[14];
                n.r[13] = n.r[13];
                n.r[12] = n.r[12];
                n.r[11] = n.r[11];
                n.r[9] = n.r[9];
                n.r[8] = n.r[8];
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802AC5ECu64;
                n.r[10] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac5ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC5EC => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac61c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC61C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3FFC)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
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
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[4] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as u32) << 11) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 11) as i32 as i64 as u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.r[16] = 0x0u64;
                n.r[17] = 0x0u64;
                n.r[18] = 0x0u64;
                n.r[19] = 0x0u64;
                n.r[20] = 0x0u64;
                n.r[21] = 0x0u64;
                n.r[21] = n.r[21];
                n.r[20] = n.r[20];
                n.r[19] = n.r[19];
                n.r[18] = n.r[18];
                n.cycles = cyc; n.pc = 0x802AC69C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac69c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC69C => {
                cyc += 12;
                n.r[17] = n.r[17];
                n.r[16] = n.r[16];
                n.r[15] = n.r[15];
                n.r[14] = n.r[14];
                n.r[13] = n.r[13];
                n.r[12] = n.r[12];
                n.r[11] = n.r[11];
                n.r[7] = 0x0u64;
                n.r[10] = 0x0u64;
                n.r[8] = n.r[8];
                n.r[31] = 0xFFFFFFFF802AC6CCu64;
                n.r[9] = n.r[9];
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802AC6CC => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac6fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC6FC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3FFC)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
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
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[4] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = ((n.r[5] as u32) << 11) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 11) as i32 as i64 as u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.r[16] = 0x0u64;
                n.r[17] = 0x0u64;
                n.r[18] = 0x0u64;
                n.r[19] = 0x0u64;
                n.r[20] = 0x0u64;
                n.r[21] = 0x0u64;
                n.r[21] = n.r[21];
                n.r[20] = n.r[20];
                n.r[19] = n.r[19];
                n.r[18] = n.r[18];
                n.cycles = cyc; n.pc = 0x802AC77C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac77c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC77C => {
                cyc += 12;
                n.r[17] = n.r[17];
                n.r[16] = n.r[16];
                n.r[15] = n.r[15];
                n.r[14] = n.r[14];
                n.r[13] = n.r[13];
                n.r[12] = n.r[12];
                n.r[11] = n.r[11];
                n.r[7] = 0x1u64;
                n.r[10] = 0x0u64;
                n.r[8] = n.r[8];
                n.r[31] = 0xFFFFFFFF802AC7ACu64;
                n.r[9] = n.r[9];
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802AC7AC => {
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
            0x802AC7DC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[17]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[16]);
                n.r[17] = n.r[4];
                n.r[15] = 0xA6u64;
                cur_pc = 0x802AC7F8;
            }
            0x802AC7F8 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC818; return;
                } else {
                    cur_pc = 0x802AC800;
                }
            }
            0x802AC800 => {
                cyc += 6;
                n.r[16] = n.r8(n.r[5] as u32) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[4] as u32).wrapping_sub(0x1), n.r[16] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AC7F8; return; }
                    cur_pc = 0x802AC7F8;
                } else {
                    n.cycles = cyc; n.pc = 0x802AC818; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac818(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC818 => {
                cyc += 17;
                n.r[10] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[2] = ((n.r[4] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                n.swl((n.r[4] as u32).wrapping_sub(0xC), n.r[10] as u32);
                n.swr((n.r[4] as u32).wrapping_sub(0x9), n.r[10] as u32);
                n.r[10] = n.r32((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.swl((n.r[4] as u32).wrapping_sub(0x8), n.r[10] as u32);
                n.swr((n.r[4] as u32).wrapping_sub(0x5), n.r[10] as u32);
                n.r[10] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.swl((n.r[4] as u32).wrapping_sub(0x4), n.r[10] as u32);
                n.swr((n.r[4] as u32).wrapping_sub(0x1), n.r[10] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AC85C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[15]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[16]);
                n.r[15] = 0xA6u64;
                cur_pc = 0x802AC870;
            }
            0x802AC870 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AC890; return;
                } else {
                    cur_pc = 0x802AC878;
                }
            }
            0x802AC878 => {
                cyc += 6;
                n.r[16] = n.r8(n.r[4] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[5] as u32).wrapping_sub(0x1), n.r[16] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802AC870; return; }
                    cur_pc = 0x802AC870;
                } else {
                    n.cycles = cyc; n.pc = 0x802AC890; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac890(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC890 => {
                cyc += 15;
                n.r[15] = n.lwl(n.r[15], n.r[4] as u32);
                n.r[15] = n.lwr(n.r[15], (n.r[4] as u32).wrapping_add(0x3));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[15] as u32);
                n.r[15] = n.lwl(n.r[15], (n.r[4] as u32).wrapping_sub(0x8));
                n.r[15] = n.lwr(n.r[15], (n.r[4] as u32).wrapping_sub(0x5));
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[15] = n.lwl(n.r[15], (n.r[4] as u32).wrapping_sub(0x4));
                n.r[15] = n.lwr(n.r[15], (n.r[4] as u32).wrapping_sub(0x1));
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac8cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC8CC => {
                cyc += 33;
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
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[19]);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x4)) as u64;
                n.r[2] = n.r16((n.r[18] as u32).wrapping_add(0x2)) as u64;
                n.r[3] = n.r16((n.r[18] as u32).wrapping_add(0x6)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x2), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x8)) as u64;
                n.r[4] = n.r16((n.r[18] as u32).wrapping_add(0xA)) as u64;
                n.r[5] = n.r16((n.r[18] as u32).wrapping_add(0xE)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x4), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0xC)) as u64;
                n.r[6] = n.r16((n.r[18] as u32).wrapping_add(0x12)) as u64;
                n.r[7] = n.r16((n.r[18] as u32).wrapping_add(0x16)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x6), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x10)) as u64;
                n.cycles = cyc; n.pc = 0x802AC94C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac94c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC94C => {
                cyc += 33;
                n.r[8] = n.r16((n.r[18] as u32).wrapping_add(0x1A)) as u64;
                n.r[9] = n.r16((n.r[18] as u32).wrapping_add(0x1E)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x8), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x14)) as u64;
                n.r[10] = n.r16((n.r[18] as u32).wrapping_add(0x22)) as u64;
                n.r[11] = n.r16((n.r[18] as u32).wrapping_add(0x26)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0xA), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x18)) as u64;
                n.r[12] = n.r16((n.r[18] as u32).wrapping_add(0x2A)) as u64;
                n.r[13] = n.r16((n.r[18] as u32).wrapping_add(0x2E)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0xC), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x1C)) as u64;
                n.r[14] = n.r16((n.r[18] as u32).wrapping_add(0x32)) as u64;
                n.r[15] = n.r16((n.r[18] as u32).wrapping_add(0x36)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0xE), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x20)) as u64;
                n.r[16] = n.r16((n.r[18] as u32).wrapping_add(0x3A)) as u64;
                n.r[17] = n.r16((n.r[18] as u32).wrapping_add(0x3E)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x10), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x24)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x20), n.r[2] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x22), n.r[3] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x12), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x28)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x24), n.r[4] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x26), n.r[5] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x14), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x2C)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x28), n.r[6] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x2A), n.r[7] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x16), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x30)) as u64;
                n.cycles = cyc; n.pc = 0x802AC9CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ac9cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AC9CC => {
                cyc += 33;
                n.w16((n.r[18] as u32).wrapping_add(0x2C), n.r[8] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x2E), n.r[9] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x18), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x34)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x30), n.r[10] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x32), n.r[11] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x1A), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x38)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x34), n.r[12] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x36), n.r[13] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x1C), n.r[19] as u16);
                n.r[19] = n.r16((n.r[18] as u32).wrapping_add(0x3C)) as u64;
                n.w16((n.r[18] as u32).wrapping_add(0x38), n.r[14] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x3A), n.r[15] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x3C), n.r[16] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x3E), n.r[17] as u16);
                n.w16((n.r[18] as u32).wrapping_add(0x1E), n.r[19] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x78));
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
                cur_pc = 0x802ACA4C;
            }
            0x802ACA4C => {
                cyc += 5;
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802aca60(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ACA60 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = 0x10000u64;
                n.w32(n.r[11] as u32, n.r[4] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x14), n.r[4] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ACAC4 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[30]);
                n.r[31] = 0xFFFFFFFF802ACAE4u64;
                n.r[3] = n.r[8];
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x802ACAE4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802ACAECu64;
                n.r[13] = n.r[30];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802acaec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ACAEC => {
                cyc += 25;
                n.r[4] = 0x10000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[30] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x14), n.r[4] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x28), n.r[30] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x8), n.r[13] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ACB50 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[30]);
                n.r[31] = 0xFFFFFFFF802ACB70u64;
                n.r[3] = n.r[8];
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x802ACB70 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802ACB78u64;
                n.r[13] = n.r[30];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802acb78(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ACB78 => {
                cyc += 25;
                n.r[4] = 0x10000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[30] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x14), n.r[30] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ACBDC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[30]);
                n.r[31] = 0xFFFFFFFF802ACBFCu64;
                n.r[3] = n.r[8];
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x802ACBFC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802ACC04u64;
                n.r[13] = n.r[30];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802acc04(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ACC04 => {
                cyc += 25;
                n.r[4] = 0x10000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[4] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x14), n.r[30] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x28), n.r[30] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802acc68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ACC68 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[4] = 0x10000u64;
                n.w32(n.r[11] as u32, n.r[8] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[11] as u32).wrapping_add(0x3C), n.r[4] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ACCCC => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD420)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                cur_pc = 0x802ACCEC;
            }
            0x802ACCEC => {
                cyc += 4;
                n.r[7] = ((n.r[5] as u32) << 4) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802accf8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ACCF8 => {
                cyc += 22;
                n.r[8] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                n.dmult(n.r[10] as i64, n.r[11] as i64);
                n.r[10] = n.r32((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.dmult(n.r[10] as i64, n.r[11] as i64);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.lo;
                n.r[12] = n.r[12].wrapping_add(n.r[10]);
                n.r[10] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.dmult(n.r[10] as i64, n.r[11] as i64);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.lo;
                cur_pc = 0x802ACD4C;
            }
            0x802ACD4C => {
                cyc += 8;
                n.r[12] = n.r[12].wrapping_add(n.r[10]);
                n.r[10] = n.r32((n.r[7] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.dmult(n.r[10] as i64, n.r[11] as i64);
                n.r[10] = n.lo;
                n.r[12] = n.r[12].wrapping_add(n.r[10]);
                n.r[12] = ((n.r[12] as i64) >> 16) as u64;
                let b_taken = n.r[6] != n.r[1];
                n.w32((n.r[9] as u32).wrapping_sub(0x4), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802ACCF8; return; }
                    cur_pc = 0x802ACCF8;
                } else {
                    cur_pc = 0x802ACD6C;
                }
            }
            0x802ACD6C => {
                cyc += 4;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[5] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ACCEC; return;
                } else {
                    cur_pc = 0x802ACD7C;
                }
            }
            0x802ACD7C => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFD420)) as i32 as i64 as u64;
                n.r[7] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802ACD88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802acd88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ACD88 => {
                cyc += 6;
                n.r[8] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[7] != 0u64;
                n.w32((n.r[18] as u32).wrapping_sub(0x4), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802ACD88; return; }
                    cur_pc = 0x802ACD88;
                } else {
                    cur_pc = 0x802ACDA0;
                }
            }
            0x802ACDA0 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ACDB8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[31] = 0xFFFFFFFF802ACDD0u64;
                n.r[3] = n.r[7];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            0x802ACDD0 => {
                cyc += 3;
                n.r[2] = n.r[30];
                n.r[31] = 0xFFFFFFFF802ACDDCu64;
                n.r[3] = n.r[7];
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x802ACDDC => {
                cyc += 23;
                n.dmult(n.r[5] as i64, n.r[2] as i64);
                n.r[7] = n.r[4];
                n.r[3] = n.r[30];
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.lo;
                n.r[4] = ((n.r[4] as i64) >> 16) as u64;
                n.dmult(n.r[6] as i64, n.r[3] as i64);
                n.r[8] = n.lo;
                n.r[8] = ((n.r[8] as i64) >> 16) as u64;
                n.r[8] = ((n.r[4] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[5] as i64, n.r[3] as i64);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.lo;
                n.r[4] = ((n.r[4] as i64) >> 16) as u64;
                n.dmult(n.r[6] as i64, n.r[2] as i64);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = n.lo;
                n.r[9] = ((n.r[9] as i64) >> 16) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ace38(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ACE38 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[31] = 0xFFFFFFFF802ACE50u64;
                n.r[3] = n.r[7];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            0x802ACE50 => {
                cyc += 3;
                n.r[2] = n.r[30];
                n.r[31] = 0xFFFFFFFF802ACE5Cu64;
                n.r[3] = n.r[7];
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            0x802ACE5C => {
                cyc += 23;
                n.dmult(n.r[4] as i64, n.r[2] as i64);
                n.r[8] = n.r[5];
                n.r[3] = n.r[30];
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.lo;
                n.r[5] = ((n.r[5] as i64) >> 16) as u64;
                n.dmult(n.r[6] as i64, n.r[3] as i64);
                n.r[7] = n.lo;
                n.r[7] = ((n.r[7] as i64) >> 16) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[6] as i64, n.r[2] as i64);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.lo;
                n.r[9] = ((n.r[9] as i64) >> 16) as u64;
                n.dmult(n.r[4] as i64, n.r[3] as i64);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[5] = n.lo;
                n.r[5] = ((n.r[5] as i64) >> 16) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ACEB8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[31] = 0xFFFFFFFF802ACED0u64;
                n.r[3] = n.r[7];
                n.cycles = cyc; n.pc = 0x802AE104; return;
            }
            0x802ACED0 => {
                cyc += 3;
                n.r[2] = n.r[30];
                n.r[31] = 0xFFFFFFFF802ACEDCu64;
                n.r[3] = n.r[7];
                n.cycles = cyc; n.pc = 0x802AE160; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802acedc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ACEDC => {
                cyc += 24;
                n.dmult(n.r[4] as i64, n.r[2] as i64);
                n.r[3] = n.r[30];
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r[6];
                n.r[5] = n.lo;
                n.dmult(n.r[5] as i64, n.r[3] as i64);
                n.r[5] = ((n.r[5] as i64) >> 16) as u64;
                n.r[7] = n.lo;
                n.r[7] = ((n.r[7] as i64) >> 16) as u64;
                n.r[7] = ((n.r[5] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[5] as i64, n.r[2] as i64);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.lo;
                n.r[8] = ((n.r[8] as i64) >> 16) as u64;
                n.dmult(n.r[4] as i64, n.r[3] as i64);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[5] = n.lo;
                n.r[5] = ((n.r[5] as i64) >> 16) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ACF3C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[30]);
                n.r[31] = 0xFFFFFFFF802ACF50u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x802ACF64; return;
            }
            0x802ACF50 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[30];
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802ACF64 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.r[5] = ((n.r[3] as u32) >> 8) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (1023i64) { 1 } else { 0 };
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                let b_taken = n.r[1] != 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802ACF88; return;
                } else {
                    cur_pc = 0x802ACF84;
                }
            }
            0x802ACF84 => {
                cyc += 2;
                n.r[5] = 0x3FFu64;
                n.cycles = cyc; n.pc = 0x802ACF88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802acf88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802ACF88 => {
                cyc += 18;
                n.r[4] = 0xFFFFFFFF802B0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCFD0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[30] = n.r16(n.r[5] as u32) as u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_add(0x2)) as u64;
                n.r[3] = n.r[3] & 0xFFu64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = ((n.r[5] as u32).wrapping_sub(n.r[30] as u32)) as i32 as i64 as u64;
                n.mult(n.r[4] as i32, n.r[3] as i32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.lo;
                n.r[4] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AD7D4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[30]);
                n.r[31] = 0xFFFFFFFF802AD7E8u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802AD7E8 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[30];
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802AD7FC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.r[5] = ((n.r[3] as u32) >> 6) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (1023i64) { 1 } else { 0 };
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                let b_taken = n.r[1] != 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AD838; return;
                } else {
                    cur_pc = 0x802AD81C;
                }
            }
            0x802AD81C => {
                cyc += 7;
                n.r[3] = n.r[3] & 0x3Fu64;
                n.r[4] = 0xFFFFFFFF802B0000u64;
                n.r[3] = ((n.r[3] as u32) << 1) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE084)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = n.r16(n.r[4] as u32) as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802AD868; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802AD838; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ad838(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802AD838 => {
                cyc += 13;
                n.r[4] = 0xFFFFFFFF802B0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD880)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[30] = n.r16(n.r[5] as u32) as u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_add(0x2)) as u64;
                n.r[3] = n.r[3] & 0x3Fu64;
                n.r[4] = ((n.r[5] as u32).wrapping_sub(n.r[30] as u32)) as i32 as i64 as u64;
                n.mult(n.r[4] as i32, n.r[3] as i32);
                n.r[4] = n.lo;
                n.r[4] = ((n.r[4] as u32) >> 6) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802AD868;
            }
            0x802AD868 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

