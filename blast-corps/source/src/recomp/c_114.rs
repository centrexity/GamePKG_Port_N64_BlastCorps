// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802CB04C {
            if v_pc < 0x802CA878 {
                if v_pc < 0x802CA490 {
                    if v_pc < 0x802CA1F8 {
                        if v_pc >= 0x802CA008 && v_pc <= 0x802CA0A8 { f_802ca008(n); }
                        else                         if v_pc >= 0x802CA0BC && v_pc <= 0x802CA140 { f_802ca0bc(n); }
                        else                         if v_pc >= 0x802CA164 && v_pc <= 0x802CA1E4 { f_802ca164(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CA1F8 && v_pc <= 0x802CA284 { f_802ca1f8(n); }
                        else                         if v_pc >= 0x802CA28C && v_pc <= 0x802CA308 { f_802ca28c(n); }
                        else                         if v_pc >= 0x802CA33C && v_pc <= 0x802CA3D8 { f_802ca33c(n); }
                        else                         if v_pc >= 0x802CA3E0 && v_pc <= 0x802CA430 { f_802ca3e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CA650 {
                        if v_pc >= 0x802CA490 && v_pc <= 0x802CA510 { f_802ca490(n); }
                        else                         if v_pc >= 0x802CA534 && v_pc <= 0x802CA5C8 { f_802ca534(n); }
                        else                         if v_pc >= 0x802CA5D0 && v_pc <= 0x802CA638 { f_802ca5d0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CA650 && v_pc <= 0x802CA6E0 { f_802ca650(n); }
                        else                         if v_pc >= 0x802CA6E8 && v_pc <= 0x802CA780 { f_802ca6e8(n); }
                        else                         if v_pc >= 0x802CA798 && v_pc <= 0x802CA7F0 { f_802ca798(n); }
                        else                         if v_pc >= 0x802CA7F8 && v_pc <= 0x802CA870 { f_802ca7f8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802CAC84 {
                    if v_pc < 0x802CAA28 {
                        if v_pc >= 0x802CA878 && v_pc <= 0x802CA8F8 { f_802ca878(n); }
                        else                         if v_pc >= 0x802CA908 && v_pc <= 0x802CA984 { f_802ca908(n); }
                        else                         if v_pc >= 0x802CA994 && v_pc <= 0x802CAA14 { f_802ca994(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CAA28 && v_pc <= 0x802CAA28 { f_802caa28(n); }
                        else                         if v_pc >= 0x802CAAA8 && v_pc <= 0x802CAB48 { f_802caaa8(n); }
                        else                         if v_pc >= 0x802CAB58 && v_pc <= 0x802CABEC { f_802cab58(n); }
                        else                         if v_pc >= 0x802CABFC && v_pc <= 0x802CAC74 { f_802cabfc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CAE70 {
                        if v_pc >= 0x802CAC84 && v_pc <= 0x802CAD18 { f_802cac84(n); }
                        else                         if v_pc >= 0x802CAD28 && v_pc <= 0x802CADC4 { f_802cad28(n); }
                        else                         if v_pc >= 0x802CADD0 && v_pc <= 0x802CAE64 { f_802cadd0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CAE70 && v_pc <= 0x802CAF04 { f_802cae70(n); }
                        else                         if v_pc >= 0x802CAF14 && v_pc <= 0x802CAF48 { f_802caf14(n); }
                        else                         if v_pc >= 0x802CAF5C && v_pc <= 0x802CAF5C { f_802caf5c(n); }
                        else                         if v_pc >= 0x802CAFDC && v_pc <= 0x802CB03C { f_802cafdc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802CB7AC {
                if v_pc < 0x802CB3E0 {
                    if v_pc < 0x802CB1F0 {
                        if v_pc >= 0x802CB04C && v_pc <= 0x802CB04C { f_802cb04c(n); }
                        else                         if v_pc >= 0x802CB0B0 && v_pc <= 0x802CB140 { f_802cb0b0(n); }
                        else                         if v_pc >= 0x802CB150 && v_pc <= 0x802CB1D8 { f_802cb150(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CB1F0 && v_pc <= 0x802CB214 { f_802cb1f0(n); }
                        else                         if v_pc >= 0x802CB224 && v_pc <= 0x802CB2B4 { f_802cb224(n); }
                        else                         if v_pc >= 0x802CB2C4 && v_pc <= 0x802CB340 { f_802cb2c4(n); }
                        else                         if v_pc >= 0x802CB344 && v_pc <= 0x802CB3D0 { f_802cb344(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CB598 {
                        if v_pc >= 0x802CB3E0 && v_pc <= 0x802CB45C { f_802cb3e0(n); }
                        else                         if v_pc >= 0x802CB470 && v_pc <= 0x802CB4E0 { f_802cb470(n); }
                        else                         if v_pc >= 0x802CB4EC && v_pc <= 0x802CB588 { f_802cb4ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CB598 && v_pc <= 0x802CB5D8 { f_802cb598(n); }
                        else                         if v_pc >= 0x802CB634 && v_pc <= 0x802CB6AC { f_802cb634(n); }
                        else                         if v_pc >= 0x802CB6C0 && v_pc <= 0x802CB6F8 { f_802cb6c0(n); }
                        else                         if v_pc >= 0x802CB720 && v_pc <= 0x802CB7A0 { f_802cb720(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802CBBBC {
                    if v_pc < 0x802CB94C {
                        if v_pc >= 0x802CB7AC && v_pc <= 0x802CB7AC { f_802cb7ac(n); }
                        else                         if v_pc >= 0x802CB82C && v_pc <= 0x802CB8C0 { f_802cb82c(n); }
                        else                         if v_pc >= 0x802CB8D4 && v_pc <= 0x802CB938 { f_802cb8d4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CB94C && v_pc <= 0x802CB94C { f_802cb94c(n); }
                        else                         if v_pc >= 0x802CB9CC && v_pc <= 0x802CBA38 { f_802cb9cc(n); }
                        else                         if v_pc >= 0x802CBA70 && v_pc <= 0x802CBB08 { f_802cba70(n); }
                        else                         if v_pc >= 0x802CBB18 && v_pc <= 0x802CBBA8 { f_802cbb18(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CBDF0 {
                        if v_pc >= 0x802CBBBC && v_pc <= 0x802CBC08 { f_802cbbbc(n); }
                        else                         if v_pc >= 0x802CBC38 && v_pc <= 0x802CBC9C { f_802cbc38(n); }
                        else                         if v_pc >= 0x802CBCC8 && v_pc <= 0x802CBD4C { f_802cbcc8(n); }
                        else                         if v_pc >= 0x802CBD5C && v_pc <= 0x802CBDE8 { f_802cbd5c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CBDF0 && v_pc <= 0x802CBE40 { f_802cbdf0(n); }
                        else                         if v_pc >= 0x802CBEA0 && v_pc <= 0x802CBF20 { f_802cbea0(n); }
                        else                         if v_pc >= 0x802CBF44 && v_pc <= 0x802CBFD0 { f_802cbf44(n); }
                        else                         if v_pc >= 0x802CBFE0 && v_pc <= 0x802CBFFC { f_802cbfe0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802CA008 || nxt > 0x802CBFFC { return; }
    }
}

pub fn f_802ca008(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA008 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802CA01Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802CA01C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802CA030u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CA030 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802CA044u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802CA044 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802CA058u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CA058 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802CA06Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802CA06C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802CA080u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CA080 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802CA094u64;
                n.r[3] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802CA094 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802CA0A8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CA0A8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802CA0BCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca0bc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA0BC => {
                cyc += 7;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802CA0D8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802CA0D8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802CA0ECu64;
                n.r[3] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802CA0EC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802CA100u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CA100 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802CA114u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802CA114 => {
                cyc += 7;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802CA130u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802CA130 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CA140 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8AA0)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA198; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CA164; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca164(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA164 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802CA198;
                } else {
                    cur_pc = 0x802CA174;
                }
            }
            0x802CA174 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802CA198;
                } else {
                    cur_pc = 0x802CA184;
                }
            }
            0x802CA184 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x7484)) as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802CA198;
                } else {
                    cur_pc = 0x802CA194;
                }
            }
            0x802CA194 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802CA198;
            }
            0x802CA198 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CA1AC => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8AA0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x74A8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x74A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA1DCu64;
                n.r[6] = 0x700u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802CA1DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA1E4u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802CA1E4 => {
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

pub fn f_802ca1f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA1F8 => {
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
                cur_pc = 0x802CA228;
            }
            0x802CA228 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8AA0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[16] = 0xFFFFFFFF80400000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                cur_pc = 0x802CA278;
            }
            0x802CA278 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA284u64;
                n.r[24] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802CA284 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA28Cu64;
                n.cycles = cyc; n.pc = 0x802CB42C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca28c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA28C => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA2B8u64;
                n.r[5] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802CA2B8 => {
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
            0x802CA308 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.r[7] = 0xAu64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA33Cu64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca33c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA33C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CA34C => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8AA0)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA388u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802CA388 => {
                cyc += 8;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6A), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x6C), n.r[12] as u16);
                n.r[2] = 0x0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA3A8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6E), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802CA3A8 => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA3B4u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802CA3B4 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.w16((n.r[28] as u32).wrapping_add(0x70), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x72), n.r[12] as u16);
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CA3D8 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8AA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CA3E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca3e0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA3E0 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x6E)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.r[17] = n.r16((n.r[28] as u32).wrapping_add(0x70)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA414u64;
                n.r[18] = n.r16((n.r[28] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB9A4; return;
            }
            0x802CA414 => {
                cyc += 5;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[8] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[8] as u16);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA428u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802CA428 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA430u64;
                n.cycles = cyc; n.pc = 0x802CB5D8; return;
            }
            0x802CA430 => {
                cyc += 24;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[11];
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[9] = n.r[12];
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[25] = 0x280u64;
                n.r[30] = 0x208u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA490u64;
                n.r[24] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca490(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA490 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA498u64;
                n.cycles = cyc; n.pc = 0x802CB42C; return;
            }
            0x802CA498 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA4C4u64;
                n.r[5] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802CA4C4 => {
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
            0x802CA4E0 => {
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
                cur_pc = 0x802CA510;
            }
            0x802CA510 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802CA534u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CA308; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca534(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA534 => {
                cyc += 11;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8AA0)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA560u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802CA560 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802CA574;
                } else {
                    cur_pc = 0x802CA56C;
                }
            }
            0x802CA56C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA574u64;
                n.cycles = cyc; n.pc = 0x802CAAFC; return;
            }
            0x802CA574 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x7BFF)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802CA58C;
                } else {
                    cur_pc = 0x802CA584;
                }
            }
            0x802CA584 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA58Cu64;
                n.cycles = cyc; n.pc = 0x802CB690; return;
            }
            0x802CA58C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA594u64;
                n.cycles = cyc; n.pc = 0x802CB5D8; return;
            }
            0x802CA594 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA59Cu64;
                n.cycles = cyc; n.pc = 0x802CB564; return;
            }
            0x802CA59C => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0x10u64;
                n.r[31] = 0xFFFFFFFF802CA5B8u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            0x802CA5B8 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7486)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA5D8; return;
                } else {
                    cur_pc = 0x802CA5C8;
                }
            }
            0x802CA5C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA5D0u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca5d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA5D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CA5E4;
                } else {
                    cur_pc = 0x802CA5D8;
                }
            }
            0x802CA5D8 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7486), n.r[9] as u8);
                cur_pc = 0x802CA5E4;
            }
            0x802CA5E4 => {
                cyc += 6;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x3E80u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA5FCu64;
                n.r[23] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802CA5FC => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA608u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802CA608 => {
                cyc += 5;
                n.r[1] = 0x44200000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CA61Cu64;
                n.r[15] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802CA61C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7488)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802CA638;
                } else {
                    cur_pc = 0x802CA62C;
                }
            }
            0x802CA62C => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802CA638u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8B74)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802CA638 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA650u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca650(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA650 => {
                cyc += 14;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[25] = 0x280u64;
                n.r[30] = 0x208u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CA688u64;
                n.r[24] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802CA688 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B58)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8B5C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CA6CC;
                } else {
                    cur_pc = 0x802CA6B0;
                }
            }
            0x802CA6B0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802CA6C4u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CA6C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CA6E0;
                } else {
                    cur_pc = 0x802CA6CC;
                }
            }
            0x802CA6CC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802CA6E0u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CA6E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA6E8u64;
                n.cycles = cyc; n.pc = 0x802CB42C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca6e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA6E8 => {
                cyc += 19;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x6420)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[8] = 0x8u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[10] = 0x64u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CA734u64;
                n.r[24] = 0xAu64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802CA734 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA73Cu64;
                n.r[24] = 0xAu64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802CA73C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA744u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802CA744 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                n.r[9] = 0xCu64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                let b_taken = n.r[5] != 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7487), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA7A0; return;
                } else {
                    cur_pc = 0x802CA75C;
                }
            }
            0x802CA75C => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802CA780u64;
                n.r[24] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802CA780 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                let b_taken = n.r[5] != 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7487), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA804; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CA798; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca798(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA798 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA8F8; return;
                } else {
                    cur_pc = 0x802CA7A0;
                }
            }
            0x802CA7A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA7A8u64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            0x802CA7A8 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802CA7B8u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7488), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802CA7B8 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CA7CC;
                } else {
                    cur_pc = 0x802CA7C8;
                }
            }
            0x802CA7C8 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802CA7CC;
            }
            0x802CA7CC => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CA7DC;
                } else {
                    cur_pc = 0x802CA7D8;
                }
            }
            0x802CA7D8 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CA7DC;
            }
            0x802CA7DC => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802CA7F0;
                } else {
                    cur_pc = 0x802CA7E8;
                }
            }
            0x802CA7E8 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CA7F0;
            }
            0x802CA7F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA89C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CA7F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca7f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA7F8 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA89C; return;
                } else {
                    cur_pc = 0x802CA804;
                }
            }
            0x802CA804 => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_sub(0x7485)) as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7488), 0u64 as u8);
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA908; return;
                } else {
                    cur_pc = 0x802CA81C;
                }
            }
            0x802CA81C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_sub(0x7486)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA908; return;
                } else {
                    cur_pc = 0x802CA82C;
                }
            }
            0x802CA82C => {
                cyc += 6;
                n.r[3] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7486), n.r[3] as u8);
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[3] as i64) < 0;
                n.r[1] = if (n.r[3] as i64) < (65i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802CA864;
                } else {
                    cur_pc = 0x802CA844;
                }
            }
            0x802CA844 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[3] as i64) < (131i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802CA85C;
                } else {
                    cur_pc = 0x802CA84C;
                }
            }
            0x802CA84C => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA884; return;
                } else {
                    cur_pc = 0x802CA854;
                }
            }
            0x802CA854 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0x82u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA884; return;
                } else {
                    cur_pc = 0x802CA85C;
                }
            }
            0x802CA85C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0x41u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA884; return;
                } else {
                    cur_pc = 0x802CA864;
                }
            }
            0x802CA864 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (-36i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[3] as i64) < (-75i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA880; return;
                } else {
                    cur_pc = 0x802CA870;
                }
            }
            0x802CA870 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA884; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CA878; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca878(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA878 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0xFFFFFFFFFFFFFFB5u64;
                if b_taken {
                    cur_pc = 0x802CA884;
                } else {
                    cur_pc = 0x802CA880;
                }
            }
            0x802CA880 => {
                cyc += 2;
                n.r[3] = 0xFFFFFFFFFFFFFFDBu64;
                cur_pc = 0x802CA884;
            }
            0x802CA884 => {
                cyc += 6;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7485), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA908; return;
                } else {
                    cur_pc = 0x802CA89C;
                }
            }
            0x802CA89C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA8A4u64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802CA8A4 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[31] = 0xFFFFFFFF802CA8B8u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2670));
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802CA8B8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x748C), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802CA8CCu64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            0x802CA8CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CA8D4u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802CA8D4 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802CA8F0u64;
                n.r[24] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802CA8F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CA908; return;
                } else {
                    cur_pc = 0x802CA8F8;
                }
            }
            0x802CA8F8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7488), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7485), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802CA908; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca908(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA908 => {
                cyc += 29;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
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
                cur_pc = 0x802CA978;
            }
            0x802CA978 => {
                cyc += 3;
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802CA984u64;
                n.r[5] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802CA984 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7487)) as i8 as i64 as u64;
                let b_taken = (n.r[9] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAAA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CA994; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ca994(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CA994 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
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
                cur_pc = 0x802CAA14;
            }
            0x802CAA14 => {
                cyc += 5;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF802CAA28u64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802caa28(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CAA28 => {
                cyc += 33;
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
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CAAA8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802caaa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CAAA8 => {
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
            0x802CAAFC => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8B76)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802CAB24;
                } else {
                    cur_pc = 0x802CAB18;
                }
            }
            0x802CAB18 => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAB84; return;
                } else {
                    cur_pc = 0x802CAB24;
                }
            }
            0x802CAB24 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAB84; return;
                } else {
                    cur_pc = 0x802CAB34;
                }
            }
            0x802CAB34 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8B76)) as i32 as i64 as u64;
                n.r[23] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CAB48u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                n.cycles = cyc; n.pc = 0x802A5ED0; return;
            }
            0x802CAB48 => {
                cyc += 4;
                n.r[23] = n.r[8];
                n.r[1] = if (n.r[23] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAB84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CAB58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cab58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CAB58 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x30000u64;
                n.r[9] = n.r[9] | 0xD40u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xAu64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CAB84u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802CAB84 => {
                cyc += 3;
                n.r[20] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[20] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CABAC;
                } else {
                    cur_pc = 0x802CAB90;
                }
            }
            0x802CAB90 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CABA4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CABA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CABC0;
                } else {
                    cur_pc = 0x802CABAC;
                }
            }
            0x802CABAC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CABC0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CABC0 => {
                cyc += 3;
                n.r[21] = 0x6u64;
                let b_taken = (n.r[20] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CABD0;
                } else {
                    cur_pc = 0x802CABCC;
                }
            }
            0x802CABCC => {
                cyc += 2;
                n.r[20] = (0u32.wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CABD0;
            }
            0x802CABD0 => {
                cyc += 6;
                n.divu(n.r[20] as u32, n.r[21] as u32);
                n.r[20] = n.lo;
                n.r[20] = n.lo;
                n.r[4] = 0xFFFFFFFF80400000u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802CABEC;
                } else {
                    cur_pc = 0x802CABE8;
                }
            }
            0x802CABE8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802CABE8); return;
            }
            0x802CABEC => {
                cyc += 4;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[3] = n.r[20];
                n.r[31] = 0xFFFFFFFF802CABFCu64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cabfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CABFC => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CAC0C;
                } else {
                    cur_pc = 0x802CAC08;
                }
            }
            0x802CAC08 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CAC0C;
            }
            0x802CAC0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CAC14u64;
                n.r[21] = ((n.r[21] as u32) >> 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802CAC14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CAC1Cu64;
                n.cycles = cyc; n.pc = 0x802CB224; return;
            }
            0x802CAC1C => {
                cyc += 8;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF8B60)) as i32 as i64 as u64;
                n.fpu_lwc1(0, n.r[21] as u32);
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC15)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802CAC60;
                } else {
                    cur_pc = 0x802CAC3C;
                }
            }
            0x802CAC3C => {
                cyc += 4;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x266C));
                n.r[18] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CAC4Cu64;
                n.fpu_s(1, 0, 0, 2);
                n.cycles = cyc; n.pc = 0x802CB3C8; return;
            }
            0x802CAC4C => {
                cyc += 3;
                n.fpu_s(60, 0, 0, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CACE4; return;
                } else {
                    cur_pc = 0x802CAC58;
                }
            }
            0x802CAC58 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CACE4; return;
                } else {
                    cur_pc = 0x802CAC60;
                }
            }
            0x802CAC60 => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC16)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAC98; return;
                } else {
                    cur_pc = 0x802CAC74;
                }
            }
            0x802CAC74 => {
                cyc += 4;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2668));
                n.r[18] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CAC84u64;
                n.fpu_s(0, 0, 0, 2);
                n.cycles = cyc; n.pc = 0x802CB3C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cac84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CAC84 => {
                cyc += 3;
                n.fpu_s(62, 0, 0, 2);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802CACE4;
                } else {
                    cur_pc = 0x802CAC90;
                }
            }
            0x802CAC90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    cur_pc = 0x802CACE4;
                } else {
                    cur_pc = 0x802CAC98;
                }
            }
            0x802CAC98 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2664));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802CACD0;
                } else {
                    cur_pc = 0x802CACB8;
                }
            }
            0x802CACB8 => {
                cyc += 4;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_s(62, 0, 0, 4);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802CACE4;
                } else {
                    cur_pc = 0x802CACC8;
                }
            }
            0x802CACC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 4, 0);
                if b_taken {
                    cur_pc = 0x802CACE4;
                } else {
                    cur_pc = 0x802CACD0;
                }
            }
            0x802CACD0 => {
                cyc += 4;
                n.fpu_s(1, 0, 0, 2);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802CACE4;
                } else {
                    cur_pc = 0x802CACE0;
                }
            }
            0x802CACE0 => {
                cyc += 2;
                n.fpu_s(6, 0, 4, 0);
                cur_pc = 0x802CACE4;
            }
            0x802CACE4 => {
                cyc += 9;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF8B60)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[21] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.fpu_s(6, 0, 0, 0);
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802CAD08u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802CAD08 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x7483)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAD28; return;
                } else {
                    cur_pc = 0x802CAD18;
                }
            }
            0x802CAD18 => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7483), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAEE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CAD28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cad28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CAD28 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1A)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802CAD48;
                } else {
                    cur_pc = 0x802CAD38;
                }
            }
            0x802CAD38 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1B)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAEE0; return;
                } else {
                    cur_pc = 0x802CAD48;
                }
            }
            0x802CAD48 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_sub(0x748E)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAEE0; return;
                } else {
                    cur_pc = 0x802CAD58;
                }
            }
            0x802CAD58 => {
                cyc += 9;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x748E), n.r[2] as u16);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802CAD7Cu64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802CAD7C => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x7482)) as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r[2] ^ 0x1u64;
                let b_taken = n.r[2] == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7482), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAE04; return;
                } else {
                    cur_pc = 0x802CAD94;
                }
            }
            0x802CAD94 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CADB0u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802CADB0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802CADC4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CADC4 => {
                cyc += 3;
                n.r[2] = 0xAu64;
                n.r[31] = 0xFFFFFFFF802CADD0u64;
                n.r[3] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cadd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CADD0 => {
                cyc += 9;
                n.r[5] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[2] = 0xAu64;
                n.r[3] = 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[5] as u32);
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[5] as u32);
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CADF4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            0x802CADF4 => {
                cyc += 4;
                n.r[5] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAE70; return;
                } else {
                    cur_pc = 0x802CAE04;
                }
            }
            0x802CAE04 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CAE20u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802CAE20 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802CAE34u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CAE34 => {
                cyc += 3;
                n.r[2] = 0xAu64;
                n.r[31] = 0xFFFFFFFF802CAE40u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            0x802CAE40 => {
                cyc += 9;
                n.r[5] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[2] = 0xAu64;
                n.r[3] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[5] as u32);
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[5] as u32);
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CAE64u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            0x802CAE64 => {
                cyc += 4;
                n.r[5] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CAE70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cae70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CAE70 => {
                cyc += 5;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[3] = 0x140u64;
                n.r[2] = 0x0u64;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CAE88;
                } else {
                    cur_pc = 0x802CAE84;
                }
            }
            0x802CAE84 => {
                cyc += 2;
                n.r[4] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CAE88;
            }
            0x802CAE88 => {
                cyc += 14;
                n.multu(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = 0x104u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[2] = 0x1A4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[4] = n.lo;
                n.divu(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = n.lo;
                n.r[4] = n.lo;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x280)) as i32 as i64 as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802CAEC4;
                } else {
                    cur_pc = 0x802CAEC0;
                }
            }
            0x802CAEC0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802CAEC0); return;
            }
            0x802CAEC4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CAECCu64;
                n.cycles = cyc; n.pc = 0x80292288; return;
            }
            0x802CAECC => {
                cyc += 5;
                n.r[2] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7483), n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x802CAEE0;
                } else {
                    cur_pc = 0x802CAEE0;
                }
            }
            0x802CAEE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CAEE8u64;
                n.r[3] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A7CB0; return;
            }
            0x802CAEE8 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB03C; return;
                } else {
                    cur_pc = 0x802CAEF0;
                }
            }
            0x802CAEF0 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC2D)) as i8 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB03C; return;
                } else {
                    cur_pc = 0x802CAF04;
                }
            }
            0x802CAF04 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x7484)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CAF48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CAF14; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802caf14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CAF14 => {
                cyc += 13;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7484), n.r[2] as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7494), 0u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7498), n.r[2] as u32);
                n.r[2] = 0x3Cu64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x749C), n.r[2] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7490), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB03C; return;
                } else {
                    cur_pc = 0x802CAF48;
                }
            }
            0x802CAF48 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x7490)) as u64;
                n.r[1] = if (n.r[12] as i64) < (23i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB03C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CAF5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802caf5c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CAF5C => {
                cyc += 33;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7490), n.r[12] as u16);
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x749C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7498)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC1800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.mult(n.r[12] as i32, n.r[10] as i32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.lo;
                n.mult(n.r[10] as i32, n.r[10] as i32);
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7498)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = n.lo;
                n.fpu_mtc1(2, n.r[13] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[13] = n.fpu_mfc1(0);
                n.r[22] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7494)) as i32 as i64 as u64;
                n.r[5] = ((n.r[12] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x749C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CAFDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cafdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CAFDC => {
                cyc += 25;
                n.w32((n.r[1] as u32).wrapping_sub(0x7494), n.r[5] as u32);
                n.r[1] = 0xFFFFFFFFC1800000u64;
                n.mult(n.r[12] as i32, n.r[10] as i32);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.lo;
                n.mult(n.r[10] as i32, n.r[10] as i32);
                n.r[13] = n.lo;
                n.fpu_mtc1(2, n.r[13] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[13] = n.fpu_mfc1(0);
                n.r[23] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_sub(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x33)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x749C), n.r[22] as u32);
                n.r[22] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7498), n.r[22] as u32);
                cur_pc = 0x802CB03C;
            }
            0x802CB03C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x7484)) as i8 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB1F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CB04C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb04c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB04C => {
                cyc += 25;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x749C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7498)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC1800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.mult(n.r[12] as i32, n.r[10] as i32);
                n.r[12] = n.lo;
                n.mult(n.r[10] as i32, n.r[10] as i32);
                n.r[13] = n.lo;
                n.fpu_mtc1(2, n.r[13] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[13] = n.fpu_mfc1(0);
                n.r[22] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7494)) as i32 as i64 as u64;
                n.r[7] = ((n.r[13] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[7] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB18C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CB0B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb0b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB0B0 => {
                cyc += 24;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7498)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x749C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC1800000u64;
                n.mult(n.r[12] as i32, n.r[10] as i32);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[12] = n.lo;
                n.mult(n.r[10] as i32, n.r[10] as i32);
                n.r[13] = n.lo;
                n.fpu_mtc1(2, n.r[13] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[13] = n.fpu_mfc1(0);
                n.r[23] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_sub(n.r[22] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[23] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CB114;
                } else {
                    cur_pc = 0x802CB110;
                }
            }
            0x802CB110 => {
                cyc += 2;
                n.r[23] = (0u32.wrapping_sub(n.r[23] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CB114;
            }
            0x802CB114 => {
                cyc += 3;
                n.r[1] = if (n.r[23] as i64) < (61i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB1F0; return;
                } else {
                    cur_pc = 0x802CB120;
                }
            }
            0x802CB120 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB1F0; return;
                } else {
                    cur_pc = 0x802CB130;
                }
            }
            0x802CB130 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB1F0; return;
                } else {
                    cur_pc = 0x802CB140;
                }
            }
            0x802CB140 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB1F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CB150; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb150(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB150 => {
                cyc += 12;
                n.r[22] = 0x2u64;
                n.divu(n.r[23] as u32, n.r[22] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7494), 0u32);
                n.r[23] = n.lo;
                n.r[23] = n.lo;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x749C), n.r[23] as u32);
                n.r[23] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    cur_pc = 0x802CB184;
                } else {
                    cur_pc = 0x802CB180;
                }
            }
            0x802CB180 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802CB180); return;
            }
            0x802CB184 => {
                cyc += 3;
                n.w32((n.r[1] as u32).wrapping_sub(0x7498), n.r[23] as u32);
                n.r[7] = 0x0u64;
                cur_pc = 0x802CB18C;
            }
            0x802CB18C => {
                cyc += 11;
                n.fpu_mtc1(0, n.r[7] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2660));
                n.fpu_w(32, 0, 0);
                n.r[1] = 0x3F800000u64;
                n.fpu_s(3, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(62, 0, 0, 2);
                let b_taken = n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    cur_pc = 0x802CB1C0;
                } else {
                    cur_pc = 0x802CB1B8;
                }
            }
            0x802CB1B8 => {
                cyc += 3;
                n.fpu_mtc1(0, n.r[1] as u32);
                cur_pc = 0x802CB1C0;
            }
            0x802CB1C0 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CB1D8u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802CB1D8 => {
                cyc += 6;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[23] = n.r32((n.r[23] as u32).wrapping_sub(0x7498)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7498), n.r[23] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB214; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CB1F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb1f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB1F0 => {
                cyc += 9;
                n.fpu_mtc1(0, 0u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7484), 0u64 as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CB214u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802CB214 => {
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

pub fn f_802cb224(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB224 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                cur_pc = 0x802CB2A4;
            }
            0x802CB2A4 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB344; return;
                } else {
                    cur_pc = 0x802CB2B4;
                }
            }
            0x802CB2B4 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB344; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CB2C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb2c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB2C4 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.r[1] = if (n.r[22] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB344; return;
                } else {
                    cur_pc = 0x802CB2D4;
                }
            }
            0x802CB2D4 => {
                cyc += 3;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x9B)) as u64;
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB344; return;
                } else {
                    cur_pc = 0x802CB2E0;
                }
            }
            0x802CB2E0 => {
                cyc += 2;
                n.r[5] = n.r32((n.r[28] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                cur_pc = 0x802CB2E4;
            }
            0x802CB2E4 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[8] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x74B8)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFFFFFFFCE0u64;
                n.r[4] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x74B0)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[8] = 0x5u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[8] = 0x28u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[8] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CB340u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8027BE7C; return;
            }
            0x802CB340 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CB344; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb344(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB344 => {
                cyc += 32;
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
                cur_pc = 0x802CB3C0;
            }
            0x802CB3C0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CB3C8 => {
                cyc += 3;
                n.r[19] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = 0x3F000000u64;
                cur_pc = 0x802CB3D0;
            }
            0x802CB3D0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = (n.r[19] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB3E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CB3E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb3e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB3E0 => {
                cyc += 2;
                n.r[19] = (0u32.wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CB3E4;
            }
            0x802CB3E4 => {
                cyc += 11;
                n.fpu_mtc1(2, n.r[19] as u32);
                n.r[19] = 0x118u64;
                n.fpu_mtc1(4, n.r[19] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.fpu_s(3, 2, 2, 4);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(2, 2, 2, 4);
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    cur_pc = 0x802CB418;
                } else {
                    cur_pc = 0x802CB410;
                }
            }
            0x802CB410 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(0, 2, 2, 4);
                if b_taken {
                    cur_pc = 0x802CB41C;
                } else {
                    cur_pc = 0x802CB418;
                }
            }
            0x802CB418 => {
                cyc += 2;
                n.fpu_s(1, 2, 4, 2);
                cur_pc = 0x802CB41C;
            }
            0x802CB41C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CB42C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B54)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB470; return;
                } else {
                    cur_pc = 0x802CB45C;
                }
            }
            0x802CB45C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8B58)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB480; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CB470; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb470(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB470 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8B5C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CB480;
            }
            0x802CB480 => {
                cyc += 15;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802CB4BCu64;
                n.r[23] = 0x3E80u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802CB4BC => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802CB4E0;
                } else {
                    cur_pc = 0x802CB4D0;
                }
            }
            0x802CB4D0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8B58)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB4EC; return;
                } else {
                    cur_pc = 0x802CB4E0;
                }
            }
            0x802CB4E0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8B5C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CB4EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb4ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB4EC => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8B54)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0xAu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CB534u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802CB534 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8B54)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CB554u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802CB554 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CB564 => {
                cyc += 2;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                cur_pc = 0x802CB568;
            }
            0x802CB568 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB5A0; return;
                } else {
                    cur_pc = 0x802CB578;
                }
            }
            0x802CB578 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB5A0; return;
                } else {
                    cur_pc = 0x802CB588;
                }
            }
            0x802CB588 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB5A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CB598; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb598(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB598 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x265C));
                if b_taken {
                    cur_pc = 0x802CB5AC;
                } else {
                    cur_pc = 0x802CB5A0;
                }
            }
            0x802CB5A0 => {
                cyc += 4;
                n.r[1] = 0x40C00000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                cur_pc = 0x802CB5AC;
            }
            0x802CB5AC => {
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
            0x802CB5D8 => {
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
                n.r[3] = 0x3Cu64;
                n.fpu_swc1(0, n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.r[3] = 0x2u64;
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

pub fn f_802cb634(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB634 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8AA0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CB650u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC7DC; return;
            }
            0x802CB650 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CB660 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8AA0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CB67Cu64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC85C; return;
            }
            0x802CB67C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CB690 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r64((n.r[4] as u32).wrapping_add(0x4A98));
                cur_pc = 0x802CB698;
            }
            0x802CB698 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[1] = 0x40u64;
                let b_taken = n.r[4] == n.r[1];
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CB6C0; return;
                } else {
                    cur_pc = 0x802CB6AC;
                }
            }
            0x802CB6AC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x55u64;
                n.r[31] = 0xFFFFFFFF802CB6C0u64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb6c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB6C0 => {
                cyc += 14;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_add(0x4A72)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0x6u64;
                n.r[6] = ((n.r[5] as i32) >> 1) as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[5] as u16);
                n.w8((n.r[1] as u32).wrapping_add(0x7BFF), 0u64 as u8);
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[6] = 0x64u64;
                n.r[5] = n.fpu_mfc1(12);
                n.r[31] = 0xFFFFFFFF802CB6F8u64;
                n.cycles = cyc; n.pc = 0x80278EB0; return;
            }
            0x802CB6F8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C00), n.r[4] as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb720(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB720 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8F34)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F38)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F3C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8F38)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8F3C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0xDu64;
                n.r[31] = 0xFFFFFFFF802CB7A0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802CB7A0 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802CB7ACu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8E80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb7ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB7AC => {
                cyc += 33;
                n.r[9] = 0xC8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.r[9] = 0x15Eu64;
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFF38u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x15Eu64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.r[9] = 0xC8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFEA2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x140u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.r[9] = 0x1F4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFEC0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x1F4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.r[9] = 0x140u64;
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE0Cu64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CB82C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb82c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB82C => {
                cyc += 12;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CB85Cu64;
                n.r[24] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            0x802CB85C => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8F34)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8F38)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFF8F3C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802CB898u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802CB898 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CB8ACu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802CB8AC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CB8C0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CB8C0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CB8D4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb8d4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB8D4 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CB8ECu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802CB8EC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CB900u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CB900 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802CB914u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CB914 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CB924u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802CB924 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CB938u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CB938 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802CB94Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb94c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB94C => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xB4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x3u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xB4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0x154u64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8F42)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CB9CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cb9cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CB9CC => {
                cyc += 17;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x70BD), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x70BC), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x70BB), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8F34)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xDu64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBA10u64;
                n.r[11] = 0x4268u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802CBA10 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0xDu64;
                n.r[5] = 0x3Cu64;
                n.r[6] = 0x19u64;
                n.r[31] = 0xFFFFFFFF802CBA28u64;
                n.r[7] = 0x19u64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802CBA28 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBA38u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802CBEF0; return;
            }
            0x802CBA38 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8F34)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8F38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBA70u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cba70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CBA70 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CBA94 => {
                cyc += 2;
                n.r[28] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802CBA98;
            }
            0x802CBA98 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8E80)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xBB8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x3E8u64;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2324)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBAD8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802CBAD8 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2324)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBAE8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802CBAE8 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2324)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBAF8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802CBAF8 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2324)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBB08u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802CBB08 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2348)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBB18u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cbb18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CBB18 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2348)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBB28u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802CBB28 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2348)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBB38u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802CBB38 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2348)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBB48u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802CBB48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBB50u64;
                n.r[5] = 0xCEu64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            0x802CBB50 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CBB60 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8E80)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802CBBA8;
                } else {
                    cur_pc = 0x802CBB84;
                }
            }
            0x802CBB84 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802CBBA8;
                } else {
                    cur_pc = 0x802CBB94;
                }
            }
            0x802CBB94 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802CBBA8;
                } else {
                    cur_pc = 0x802CBBA4;
                }
            }
            0x802CBBA4 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802CBBA8;
            }
            0x802CBBA8 => {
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

pub fn f_802cbbbc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CBBBC => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8E80)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x70C8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x70C4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBBECu64;
                n.r[6] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802CBBEC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBBF4u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802CBBF4 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CBC08 => {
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
                n.cycles = cyc; n.pc = 0x802CBC38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cbc38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CBC38 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8E80)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[16] = 0xFFFFFFFF80400000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                cur_pc = 0x802CBC88;
            }
            0x802CBC88 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBC94u64;
                n.r[24] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802CBC94 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBC9Cu64;
                n.cycles = cyc; n.pc = 0x802CC70C; return;
            }
            0x802CBC9C => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBCC8u64;
                n.r[5] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cbcc8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CBCC8 => {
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
            0x802CBD18 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[7] = 0xDu64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBD4Cu64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802CBD4C => {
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

pub fn f_802cbd5c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CBD5C => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8E80)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBD98u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802CBD98 => {
                cyc += 8;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6A), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x6C), n.r[12] as u16);
                n.r[2] = 0x0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBDB8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6E), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802CBDB8 => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBDC4u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802CBDC4 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.w16((n.r[28] as u32).wrapping_add(0x70), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x72), n.r[12] as u16);
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CBDE8 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8E80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CBDF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cbdf0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CBDF0 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x6E)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.r[17] = n.r16((n.r[28] as u32).wrapping_add(0x70)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBE24u64;
                n.r[18] = n.r16((n.r[28] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB9A4; return;
            }
            0x802CBE24 => {
                cyc += 5;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[8] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[8] as u16);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBE38u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802CBE38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBE40u64;
                n.cycles = cyc; n.pc = 0x802CC8B8; return;
            }
            0x802CBE40 => {
                cyc += 24;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[11];
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[9] = n.r[12];
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[25] = 0x2BCu64;
                n.r[30] = 0x190u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBEA0u64;
                n.r[24] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cbea0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CBEA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBEA8u64;
                n.cycles = cyc; n.pc = 0x802CC70C; return;
            }
            0x802CBEA8 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBED4u64;
                n.r[5] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802CBED4 => {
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
            0x802CBEF0 => {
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
                cur_pc = 0x802CBF20;
            }
            0x802CBF20 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802CBF44u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CBD18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cbf44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CBF44 => {
                cyc += 11;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8E80)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8B80)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8F28)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CBF70u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8F30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802CBF70 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBF78u64;
                n.r[5] = 0xDu64;
                n.cycles = cyc; n.pc = 0x802C4724; return;
            }
            0x802CBF78 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802CBF8C;
                } else {
                    cur_pc = 0x802CBF84;
                }
            }
            0x802CBF84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBF8Cu64;
                n.cycles = cyc; n.pc = 0x802CC400; return;
            }
            0x802CBF8C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x7BFF)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802CBFA4;
                } else {
                    cur_pc = 0x802CBF9C;
                }
            }
            0x802CBF9C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBFA4u64;
                n.cycles = cyc; n.pc = 0x802CB690; return;
            }
            0x802CBFA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBFACu64;
                n.cycles = cyc; n.pc = 0x802CC8B8; return;
            }
            0x802CBFAC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBFB4u64;
                n.cycles = cyc; n.pc = 0x802CC844; return;
            }
            0x802CBFB4 => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0x14u64;
                n.r[31] = 0xFFFFFFFF802CBFD0u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            0x802CBFD0 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x70BC)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CBFF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CBFE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cbfe0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CBFE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CBFE8u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802CBFE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CBFFC;
                } else {
                    cur_pc = 0x802CBFF0;
                }
            }
            0x802CBFF0 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x70BC), n.r[9] as u8);
                cur_pc = 0x802CBFFC;
            }
            0x802CBFFC => {
                cyc += 6;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x2EE0u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CC014u64;
                n.r[23] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

