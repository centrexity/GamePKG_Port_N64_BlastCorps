// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802DD0C0 {
            if v_pc < 0x802DC818 {
                if v_pc < 0x802DC384 {
                    if v_pc < 0x802DC1A8 {
                        if v_pc >= 0x802DC000 && v_pc <= 0x802DC084 { f_802dc000(n); }
                        else                         if v_pc >= 0x802DC0A0 && v_pc <= 0x802DC130 { f_802dc0a0(n); }
                        else                         if v_pc >= 0x802DC14C && v_pc <= 0x802DC194 { f_802dc14c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DC1A8 && v_pc <= 0x802DC228 { f_802dc1a8(n); }
                        else                         if v_pc >= 0x802DC248 && v_pc <= 0x802DC2C8 { f_802dc248(n); }
                        else                         if v_pc >= 0x802DC2D0 && v_pc <= 0x802DC378 { f_802dc2d0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DC570 {
                        if v_pc >= 0x802DC384 && v_pc <= 0x802DC418 { f_802dc384(n); }
                        else                         if v_pc >= 0x802DC420 && v_pc <= 0x802DC490 { f_802dc420(n); }
                        else                         if v_pc >= 0x802DC4C4 && v_pc <= 0x802DC55C { f_802dc4c4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DC570 && v_pc <= 0x802DC604 { f_802dc570(n); }
                        else                         if v_pc >= 0x802DC60C && v_pc <= 0x802DC6A4 { f_802dc60c(n); }
                        else                         if v_pc >= 0x802DC6B8 && v_pc <= 0x802DC6F0 { f_802dc6b8(n); }
                        else                         if v_pc >= 0x802DC770 && v_pc <= 0x802DC80C { f_802dc770(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802DCC80 {
                    if v_pc < 0x802DCA14 {
                        if v_pc >= 0x802DC818 && v_pc <= 0x802DC8C4 { f_802dc818(n); }
                        else                         if v_pc >= 0x802DC8CC && v_pc <= 0x802DC968 { f_802dc8cc(n); }
                        else                         if v_pc >= 0x802DC978 && v_pc <= 0x802DC9C8 { f_802dc978(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DCA14 && v_pc <= 0x802DCA6C { f_802dca14(n); }
                        else                         if v_pc >= 0x802DCA9C && v_pc <= 0x802DCAF0 { f_802dca9c(n); }
                        else                         if v_pc >= 0x802DCB34 && v_pc <= 0x802DCBB0 { f_802dcb34(n); }
                        else                         if v_pc >= 0x802DCBD0 && v_pc <= 0x802DCC64 { f_802dcbd0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DCE60 {
                        if v_pc >= 0x802DCC80 && v_pc <= 0x802DCD18 { f_802dcc80(n); }
                        else                         if v_pc >= 0x802DCD28 && v_pc <= 0x802DCDA4 { f_802dcd28(n); }
                        else                         if v_pc >= 0x802DCDB4 && v_pc <= 0x802DCE34 { f_802dcdb4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DCE60 && v_pc <= 0x802DCEF0 { f_802dce60(n); }
                        else                         if v_pc >= 0x802DCF08 && v_pc <= 0x802DCF9C { f_802dcf08(n); }
                        else                         if v_pc >= 0x802DCFA8 && v_pc <= 0x802DD024 { f_802dcfa8(n); }
                        else                         if v_pc >= 0x802DD038 && v_pc <= 0x802DD0B8 { f_802dd038(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802DD874 {
                if v_pc < 0x802DD464 {
                    if v_pc < 0x802DD290 {
                        if v_pc >= 0x802DD0C0 && v_pc <= 0x802DD154 { f_802dd0c0(n); }
                        else                         if v_pc >= 0x802DD168 && v_pc <= 0x802DD1E0 { f_802dd168(n); }
                        else                         if v_pc >= 0x802DD1F4 && v_pc <= 0x802DD280 { f_802dd1f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DD290 && v_pc <= 0x802DD318 { f_802dd290(n); }
                        else                         if v_pc >= 0x802DD328 && v_pc <= 0x802DD3A4 { f_802dd328(n); }
                        else                         if v_pc >= 0x802DD3B8 && v_pc <= 0x802DD454 { f_802dd3b8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DD61C {
                        if v_pc >= 0x802DD464 && v_pc <= 0x802DD4E0 { f_802dd464(n); }
                        else                         if v_pc >= 0x802DD4F4 && v_pc <= 0x802DD548 { f_802dd4f4(n); }
                        else                         if v_pc >= 0x802DD584 && v_pc <= 0x802DD614 { f_802dd584(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DD61C && v_pc <= 0x802DD694 { f_802dd61c(n); }
                        else                         if v_pc >= 0x802DD6B8 && v_pc <= 0x802DD734 { f_802dd6b8(n); }
                        else                         if v_pc >= 0x802DD748 && v_pc <= 0x802DD7C0 { f_802dd748(n); }
                        else                         if v_pc >= 0x802DD7D4 && v_pc <= 0x802DD86C { f_802dd7d4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802DDC94 {
                    if v_pc < 0x802DDA44 {
                        if v_pc >= 0x802DD874 && v_pc <= 0x802DD904 { f_802dd874(n); }
                        else                         if v_pc >= 0x802DD918 && v_pc <= 0x802DD994 { f_802dd918(n); }
                        else                         if v_pc >= 0x802DD9A8 && v_pc <= 0x802DDA30 { f_802dd9a8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DDA44 && v_pc <= 0x802DDACC { f_802dda44(n); }
                        else                         if v_pc >= 0x802DDAE0 && v_pc <= 0x802DDB64 { f_802ddae0(n); }
                        else                         if v_pc >= 0x802DDB78 && v_pc <= 0x802DDBBC { f_802ddb78(n); }
                        else                         if v_pc >= 0x802DDBF4 && v_pc <= 0x802DDC58 { f_802ddbf4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DDE70 {
                        if v_pc >= 0x802DDC94 && v_pc <= 0x802DDD40 { f_802ddc94(n); }
                        else                         if v_pc >= 0x802DDD4C && v_pc <= 0x802DDDB8 { f_802ddd4c(n); }
                        else                         if v_pc >= 0x802DDDBC && v_pc <= 0x802DDE60 { f_802dddbc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DDE70 && v_pc <= 0x802DDE70 { f_802dde70(n); }
                        else                         if v_pc >= 0x802DDEC4 && v_pc <= 0x802DDF44 { f_802ddec4(n); }
                        else                         if v_pc >= 0x802DDF68 && v_pc <= 0x802DDFE4 { f_802ddf68(n); }
                        else                         if v_pc >= 0x802DDFF8 && v_pc <= 0x802DDFF8 { f_802ddff8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802DC000 || nxt > 0x802DDFF8 { return; }
    }
}

pub fn f_802dc000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC000 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802DC018;
                } else {
                    cur_pc = 0x802DC00C;
                }
            }
            0x802DC00C => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x802DC018;
                } else {
                    cur_pc = 0x802DC014;
                }
            }
            0x802DC014 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802DC014); return;
            }
            0x802DC018 => {
                cyc += 12;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = n.hi;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802DC064;
                } else {
                    cur_pc = 0x802DC048;
                }
            }
            0x802DC048 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DC050u64;
                n.r[4] = n.r[9];
                n.cycles = cyc; n.pc = 0x802DC178; return;
            }
            0x802DC050 => {
                cyc += 5;
                n.r[10] = n.r[2];
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = n.r[10];
                n.r[31] = 0xFFFFFFFF802DC064u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC130; return;
            }
            0x802DC064 => {
                cyc += 2;
                let j_tgt = n.r[18] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC06C => {
                cyc += 6;
                n.r[1] = 0x30000000u64;
                n.r[9] = n.r[8] & n.r[1];
                n.r[9] = ((n.r[9] as u32) >> 28) as i32 as i64 as u64;
                n.r[10] = 0x1u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBF88; return;
                } else {
                    cur_pc = 0x802DC084;
                }
            }
            0x802DC084 => {
                cyc += 7;
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[1] = 0x20000000u64;
                n.r[9] = 0x1u64;
                n.r[27] = n.r[27] | n.r[1];
                n.w32((n.r[26] as u32).wrapping_add(0x18), n.r[9] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[26] as u32).wrapping_add(0x118), n.r[27] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DBF70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DC0A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc0a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC0A0 => {
                cyc += 20;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                n.r[8] = n.cop0_r32(12, cyc);
                n.r[27] = n.r32((n.r[5] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x2u64;
                n.w32((n.r[5] as u32).wrapping_add(0x118), n.r[8] as u32);
                n.w64((n.r[5] as u32).wrapping_add(0x98), n.r[16]);
                n.w64((n.r[5] as u32).wrapping_add(0xA0), n.r[17]);
                n.w64((n.r[5] as u32).wrapping_add(0xA8), n.r[18]);
                n.w64((n.r[5] as u32).wrapping_add(0xB0), n.r[19]);
                n.w64((n.r[5] as u32).wrapping_add(0xB8), n.r[20]);
                n.w64((n.r[5] as u32).wrapping_add(0xC0), n.r[21]);
                n.w64((n.r[5] as u32).wrapping_add(0xC8), n.r[22]);
                n.w64((n.r[5] as u32).wrapping_add(0xD0), n.r[23]);
                n.w64((n.r[5] as u32).wrapping_add(0xE8), n.r[28]);
                n.w64((n.r[5] as u32).wrapping_add(0xF0), n.r[29]);
                n.w64((n.r[5] as u32).wrapping_add(0xF8), n.r[30]);
                n.w64((n.r[5] as u32).wrapping_add(0x100), n.r[31]);
                let b_taken = n.r[27] == 0u64;
                n.w32((n.r[5] as u32).wrapping_add(0x11C), n.r[31] as u32);
                if b_taken {
                    cur_pc = 0x802DC110;
                } else {
                    cur_pc = 0x802DC0F0;
                }
            }
            0x802DC0F0 => {
                cyc += 9;
                n.r[27] = n.fpu_cfc1(31);
                n.fpu_sdc1(20, (n.r[5] as u32).wrapping_add(0x180));
                n.fpu_sdc1(22, (n.r[5] as u32).wrapping_add(0x188));
                n.fpu_sdc1(24, (n.r[5] as u32).wrapping_add(0x190));
                n.fpu_sdc1(26, (n.r[5] as u32).wrapping_add(0x198));
                n.fpu_sdc1(28, (n.r[5] as u32).wrapping_add(0x1A0));
                n.fpu_sdc1(30, (n.r[5] as u32).wrapping_add(0x1A8));
                n.w32((n.r[5] as u32).wrapping_add(0x12C), n.r[27] as u32);
                cur_pc = 0x802DC110;
            }
            0x802DC110 => {
                cyc += 4;
                n.r[27] = 0xFFFFFFFFA4300000u64;
                n.r[27] = n.r32((n.r[27] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                n.w32((n.r[5] as u32).wrapping_add(0x128), n.r[27] as u32);
                if b_taken {
                    cur_pc = 0x802DC128;
                } else {
                    cur_pc = 0x802DC120;
                }
            }
            0x802DC120 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DC128u64;
                n.cycles = cyc; n.pc = 0x802DC130; return;
            }
            0x802DC128 => {
                cyc += 2;
                n.cycles = cyc; n.pc = 0x802DC188; return;
            }
            0x802DC130 => {
                cyc += 7;
                n.r[24] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r[4];
                n.r[14] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC164; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DC14C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc14c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC14C => {
                cyc += 6;
                n.r[25] = n.r[24];
                n.r[24] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DC14C; return; }
                    cur_pc = 0x802DC14C;
                } else {
                    cur_pc = 0x802DC164;
                }
            }
            0x802DC164 => {
                cyc += 5;
                n.r[24] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[5] as u32);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[5] as u32).wrapping_add(0x8), n.r[4] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC178 => {
                cyc += 4;
                n.r[2] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[4] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC188 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[31] = 0xFFFFFFFF802DC194u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7768)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC178; return;
            }
            0x802DC194 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7770), n.r[2] as u32);
                n.r[8] = 0x4u64;
                n.w16((n.r[2] as u32).wrapping_add(0x10), n.r[8] as u16);
                n.r[26] = n.r[2];
                n.cycles = cyc; n.pc = 0x802DC1A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc1a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC1A8 => {
                cyc += 28;
                n.r[27] = n.r64((n.r[26] as u32).wrapping_add(0x108));
                n.r[1] = n.r64((n.r[26] as u32).wrapping_add(0x20));
                n.r[2] = n.r64((n.r[26] as u32).wrapping_add(0x28));
                n.lo = n.r[27];
                n.r[27] = n.r64((n.r[26] as u32).wrapping_add(0x110));
                n.r[3] = n.r64((n.r[26] as u32).wrapping_add(0x30));
                n.r[4] = n.r64((n.r[26] as u32).wrapping_add(0x38));
                n.r[5] = n.r64((n.r[26] as u32).wrapping_add(0x40));
                n.r[6] = n.r64((n.r[26] as u32).wrapping_add(0x48));
                n.r[7] = n.r64((n.r[26] as u32).wrapping_add(0x50));
                n.r[8] = n.r64((n.r[26] as u32).wrapping_add(0x58));
                n.r[9] = n.r64((n.r[26] as u32).wrapping_add(0x60));
                n.r[10] = n.r64((n.r[26] as u32).wrapping_add(0x68));
                n.r[11] = n.r64((n.r[26] as u32).wrapping_add(0x70));
                n.r[12] = n.r64((n.r[26] as u32).wrapping_add(0x78));
                n.r[13] = n.r64((n.r[26] as u32).wrapping_add(0x80));
                n.r[14] = n.r64((n.r[26] as u32).wrapping_add(0x88));
                n.r[15] = n.r64((n.r[26] as u32).wrapping_add(0x90));
                n.r[16] = n.r64((n.r[26] as u32).wrapping_add(0x98));
                n.r[17] = n.r64((n.r[26] as u32).wrapping_add(0xA0));
                n.r[18] = n.r64((n.r[26] as u32).wrapping_add(0xA8));
                n.r[19] = n.r64((n.r[26] as u32).wrapping_add(0xB0));
                n.r[20] = n.r64((n.r[26] as u32).wrapping_add(0xB8));
                n.r[21] = n.r64((n.r[26] as u32).wrapping_add(0xC0));
                n.r[22] = n.r64((n.r[26] as u32).wrapping_add(0xC8));
                n.r[23] = n.r64((n.r[26] as u32).wrapping_add(0xD0));
                n.r[24] = n.r64((n.r[26] as u32).wrapping_add(0xD8));
                cur_pc = 0x802DC214;
            }
            0x802DC214 => {
                cyc += 6;
                n.r[25] = n.r64((n.r[26] as u32).wrapping_add(0xE0));
                n.r[28] = n.r64((n.r[26] as u32).wrapping_add(0xE8));
                n.hi = n.r[27];
                n.r[29] = n.r64((n.r[26] as u32).wrapping_add(0xF0));
                n.r[30] = n.r64((n.r[26] as u32).wrapping_add(0xF8));
                cur_pc = 0x802DC228;
            }
            0x802DC228 => {
                cyc += 8;
                n.r[31] = n.r64((n.r[26] as u32).wrapping_add(0x100));
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.cop0_w32(14, n.r[27] as u32, cyc);
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.cop0_w32(12, n.r[27] as u32, cyc);
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[27] == 0u64;
                n.cycles = cyc; n.pc = if b_taken { 0x802DC290 } else { 0x802DC248 }; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc248(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC248 => {
                cyc += 19;
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[27] as u32);
                n.fpu_ldc1(0, (n.r[26] as u32).wrapping_add(0x130));
                n.fpu_ldc1(2, (n.r[26] as u32).wrapping_add(0x138));
                n.fpu_ldc1(4, (n.r[26] as u32).wrapping_add(0x140));
                n.fpu_ldc1(6, (n.r[26] as u32).wrapping_add(0x148));
                n.fpu_ldc1(8, (n.r[26] as u32).wrapping_add(0x150));
                n.fpu_ldc1(10, (n.r[26] as u32).wrapping_add(0x158));
                n.fpu_ldc1(12, (n.r[26] as u32).wrapping_add(0x160));
                n.fpu_ldc1(14, (n.r[26] as u32).wrapping_add(0x168));
                n.fpu_ldc1(16, (n.r[26] as u32).wrapping_add(0x170));
                n.fpu_ldc1(18, (n.r[26] as u32).wrapping_add(0x178));
                n.fpu_ldc1(20, (n.r[26] as u32).wrapping_add(0x180));
                n.fpu_ldc1(22, (n.r[26] as u32).wrapping_add(0x188));
                n.fpu_ldc1(24, (n.r[26] as u32).wrapping_add(0x190));
                n.fpu_ldc1(26, (n.r[26] as u32).wrapping_add(0x198));
                n.fpu_ldc1(28, (n.r[26] as u32).wrapping_add(0x1A0));
                n.fpu_ldc1(30, (n.r[26] as u32).wrapping_add(0x1A8));
                cur_pc = 0x802DC290;
            }
            0x802DC290 => {
                cyc += 14;
                n.r[27] = n.r32((n.r[26] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[27] = ((n.r[27] as u32) << 1) as i32 as i64 as u64;
                n.r[26] = 0xFFFFFFFF80310000u64;
                n.r[26] = ((n.r[26] as u32).wrapping_add(0xFFFFDAD0)) as i32 as i64 as u64;
                n.r[27] = ((n.r[27] as u32).wrapping_add(n.r[26] as u32)) as i32 as i64 as u64;
                n.r[27] = n.r16(n.r[27] as u32) as u64;
                n.r[26] = 0xFFFFFFFFA4300000u64;
                n.r[26] = ((n.r[26] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32(n.r[26] as u32, n.r[27] as u32);
                n.cycles = cyc; n.cop0_eret(); return;
            }
            0x802DC2C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DC2D0u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802D67F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc2d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC2D0 => {
                cyc += 22;
                n.r[8] = n.cop0_r32(10, cyc);
                n.r[9] = 0x1Fu64;
                n.cop0_w32(0, n.r[9] as u32, cyc);
                n.cop0_w32(5, 0u32, cyc);
                n.r[10] = 0x17u64;
                n.r[9] = 0xFFFFFFFFC0000000u64;
                n.cop0_w32(10, n.r[9] as u32, cyc);
                n.r[9] = 0xFFFFFFFF80000000u64;
                n.r[11] = ((n.r[9] as u32) >> 6) as i32 as i64 as u64;
                n.r[11] = n.r[11] | n.r[10];
                n.cop0_w32(2, n.r[11] as u32, cyc);
                n.r[9] = 0x1u64;
                n.cop0_w32(3, n.r[9] as u32, cyc);
                n.cop0_tlb(2);
                n.cop0_w32(10, n.r[8] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC330 => {
                cyc += 8;
                n.r[8] = n.cop0_r32(12, cyc);
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[9] = n.r[8] & n.r[1];
                n.cop0_w32(12, n.r[9] as u32, cyc);
                n.r[2] = n.r[8] & 0x1u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC350 => {
                cyc += 7;
                n.r[8] = n.cop0_r32(12, cyc);
                n.r[8] = n.r[8] | n.r[4];
                n.cop0_w32(12, n.r[8] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC370 => {
                cyc += 3;
                n.r[6] = n.r[4];
                n.r[7] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                cur_pc = 0x802DC378;
            }
            0x802DC378 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC3A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DC384; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc384(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC384 => {
                cyc += 2;
                let b_taken = n.r[7] != n.r[5];
                if b_taken {
                    cur_pc = 0x802DC398;
                } else {
                    cur_pc = 0x802DC38C;
                }
            }
            0x802DC38C => {
                cyc += 3;
                n.r[14] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[6] as u32, n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802DC3A8;
                } else {
                    cur_pc = 0x802DC398;
                }
            }
            0x802DC398 => {
                cyc += 4;
                n.r[6] = n.r[7];
                n.r[7] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = n.r[7] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DC384; return; }
                    cur_pc = 0x802DC384;
                } else {
                    cur_pc = 0x802DC3A8;
                }
            }
            0x802DC3A8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC3B0 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7780), n.r[14] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF2D0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2D8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DC3DCu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x802DC3DC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2D8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DC3F0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802DC3F0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC400 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7780)) as i32 as i64 as u64;
                cur_pc = 0x802DC408;
            }
            0x802DC408 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC420; return;
                } else {
                    cur_pc = 0x802DC418;
                }
            }
            0x802DC418 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DC420u64;
                n.cycles = cyc; n.pc = 0x802DC3B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc420(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC420 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2D8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DC434u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DC434 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC444 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2D8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DC460u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802DC460 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC470 => {
                cyc += 2;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802DC480;
                } else {
                    cur_pc = 0x802DC478;
                }
            }
            0x802DC478 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                cur_pc = 0x802DC480;
            }
            0x802DC480 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC490 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.r[14] = 0xFFFFFFFFA4600000u64;
                n.r[16] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = n.r[16] & 0x3u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC4D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DC4C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc4c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC4C4 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFFA4600000u64;
                n.r[16] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = n.r[16] & 0x3u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DC4C4; return; }
                    cur_pc = 0x802DC4C4;
                } else {
                    cur_pc = 0x802DC4D8;
                }
            }
            0x802DC4D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DC4E0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802DC4E0 => {
                cyc += 14;
                n.r[8] = 0xFFFFFFFFA4600000u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[9] = 0xFFFFFFFF80000000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x308)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[11] = n.r[9] | n.r[10];
                n.r[12] = n.r[11] & n.r[1];
                n.r[13] = 0xFFFFFFFFA4600000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802DC528;
                } else {
                    cur_pc = 0x802DC518;
                }
            }
            0x802DC518 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                if b_taken {
                    cur_pc = 0x802DC53C;
                } else {
                    cur_pc = 0x802DC520;
                }
            }
            0x802DC520 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802DC550;
                } else {
                    cur_pc = 0x802DC528;
                }
            }
            0x802DC528 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFA4600000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[24] as u32).wrapping_add(0xC), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802DC558;
                } else {
                    cur_pc = 0x802DC53C;
                }
            }
            0x802DC53C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFA4600000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x802DC558;
                } else {
                    cur_pc = 0x802DC550;
                }
            }
            0x802DC550 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802DC55C;
                } else {
                    cur_pc = 0x802DC558;
                }
            }
            0x802DC558 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802DC55C;
            }
            0x802DC55C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc570(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC570 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                cur_pc = 0x802DC590;
            }
            0x802DC590 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802DC5A4u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DC5A4 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.r[16] = n.r16(n.r[24] as u32) as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0xBu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC648; return;
                } else {
                    cur_pc = 0x802DC5B8;
                }
            }
            0x802DC5B8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0xCu64;
                if b_taken {
                    cur_pc = 0x802DC5D0;
                } else {
                    cur_pc = 0x802DC5C0;
                }
            }
            0x802DC5C0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC60C; return;
                } else {
                    cur_pc = 0x802DC5C8;
                }
            }
            0x802DC5C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC668; return;
                } else {
                    cur_pc = 0x802DC5D0;
                }
            }
            0x802DC5D0 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802DC5E4u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DC5E4 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[25] = n.r32((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DC604u64;
                n.r[7] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC604 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC670; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DC60C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc60c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC60C => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802DC620u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DC620 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = 0x1u64;
                n.r[25] = n.r32((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DC640u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC640 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[2] as u32);
                if b_taken {
                    cur_pc = 0x802DC670;
                } else {
                    cur_pc = 0x802DC648;
                }
            }
            0x802DC648 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DC65Cu64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802DC65C => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802DC670;
                } else {
                    cur_pc = 0x802DC668;
                }
            }
            0x802DC668 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                cur_pc = 0x802DC670;
            }
            0x802DC670 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC590; return;
                } else {
                    cur_pc = 0x802DC67C;
                }
            }
            0x802DC67C => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802DC690u64;
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802DC690 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[4] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DC6A4u64;
                n.r[5] = n.r[9];
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802DC6A4 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF802DC6B8u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc6b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC6B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC590; return;
                } else {
                    cur_pc = 0x802DC6C0;
                }
            }
            0x802DC6C0 => {
                cyc += 9;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC6F0 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCEC), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0xCF0), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCE8), 0u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCE4), 0u32);
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[10] = 0x0u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = 0x0u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x18), 0u32);
                n.cycles = cyc; n.pc = 0x802DC770; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc770(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC770 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[24] as u32).wrapping_add(0x1C), 0u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC77C => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                cur_pc = 0x802DC784;
            }
            0x802DC784 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[15] == n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC8E4; return;
                } else {
                    cur_pc = 0x802DC798;
                }
            }
            0x802DC798 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[24];
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802DC7C0;
                } else {
                    cur_pc = 0x802DC7AC;
                }
            }
            0x802DC7AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DC7B4u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2EB0; return;
            }
            0x802DC7B4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80400000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCE0), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC8E4; return;
                } else {
                    cur_pc = 0x802DC7C0;
                }
            }
            0x802DC7C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DC7C8u64;
                n.cycles = cyc; n.pc = 0x802D9820; return;
            }
            0x802DC7C8 => {
                cyc += 17;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0xCE0)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0xCE0), n.r[8] as u32);
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = 0x0u64;
                n.r[25] = n.r[15];
                n.r[1] = if n.r[14] < n.r[12] { 1 } else { 0 };
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.r[13] = n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC860; return;
                } else {
                    cur_pc = 0x802DC80C;
                }
            }
            0x802DC80C => {
                cyc += 3;
                n.r[1] = if n.r[12] < n.r[14] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if n.r[13] < n.r[15] { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC820; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DC818; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc818(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC818 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802DC860;
                } else {
                    cur_pc = 0x802DC820;
                }
            }
            0x802DC820 => {
                cyc += 14;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.r[11] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[25] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < n.r[13] { 1 } else { 0 };
                n.r[8] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.w32((n.r[25] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DC858u64;
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC8F4; return;
            }
            0x802DC858 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC8E4; return;
                } else {
                    cur_pc = 0x802DC860;
                }
            }
            0x802DC860 => {
                cyc += 16;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802DC8B0;
                } else {
                    cur_pc = 0x802DC8A0;
                }
            }
            0x802DC8A0 => {
                cyc += 4;
                n.r[4] = n.r[14];
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DC8B0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802DC8B0 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC8CC; return;
                } else {
                    cur_pc = 0x802DC8C4;
                }
            }
            0x802DC8C4 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC798; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DC8CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc8cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC8CC => {
                cyc += 4;
                n.w32((n.r[15] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF802DC8DCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC968; return;
            }
            0x802DC8DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC798; return;
                } else {
                    cur_pc = 0x802DC8E4;
                }
            }
            0x802DC8E4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC8F4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DC908u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802DC908 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DC910u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x802D9820; return;
            }
            0x802DC910 => {
                cyc += 16;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCE0), n.r[2] as u32);
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0xCE0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r[14];
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = 0x0u64;
                n.r[1] = if n.r[11] < n.r[9] { 1 } else { 0 };
                n.r[10] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF802DC950u64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x802E2EB0; return;
            }
            0x802DC950 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DC958u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802DC958 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DC968 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802DC978u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dc978(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DC978 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[9] = n.r32((n.r[24] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                let b_taken = n.r[15] == n.r[14];
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCA44; return;
                } else {
                    cur_pc = 0x802DC9A4;
                }
            }
            0x802DC9A4 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[15] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[10] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if n.r[10] < n.r[8] { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCA44; return;
                } else {
                    cur_pc = 0x802DC9B8;
                }
            }
            0x802DC9B8 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if n.r[11] < n.r[9] { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802DC9C8;
                } else {
                    cur_pc = 0x802DC9C0;
                }
            }
            0x802DC9C0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCA44; return;
                } else {
                    cur_pc = 0x802DC9C8;
                }
            }
            0x802DC9C8 => {
                cyc += 19;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[13] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[24] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[1] = if n.r[13] < n.r[15] { 1 } else { 0 };
                n.r[8] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[24];
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCA44; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DCA14; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dca14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DCA14 => {
                cyc += 7;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC9C8; return;
                } else {
                    cur_pc = 0x802DCA30;
                }
            }
            0x802DCA30 => {
                cyc += 3;
                n.r[1] = if n.r[12] < n.r[14] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if n.r[15] < n.r[13] { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802DCA44;
                } else {
                    cur_pc = 0x802DCA3C;
                }
            }
            0x802DCA3C => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DC9C8; return;
                } else {
                    cur_pc = 0x802DCA44;
                }
            }
            0x802DCA44 => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.w32((n.r[25] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7790)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[10] == n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCA9C; return;
                } else {
                    cur_pc = 0x802DCA6C;
                }
            }
            0x802DCA6C => {
                cyc += 13;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < n.r[15] { 1 } else { 0 };
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.w32((n.r[10] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DCA9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dca9c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DCA9C => {
                cyc += 16;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF802DCADCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802DCADC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DCAF0 => {
                cyc += 17;
                n.r[8] = n.cop0_r32(10, cyc);
                n.r[9] = n.r[8] & 0xFFu64;
                n.r[1] = 0xFFFFFFFFFFFFE000u64;
                n.r[10] = n.r[4] & n.r[1];
                n.r[9] = n.r[9] | n.r[10];
                n.cop0_w32(10, n.r[9] as u32, cyc);
                n.cop0_tlb(8);
                n.r[11] = n.cop0_r32(0, cyc);
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[11] = n.r[11] & n.r[1];
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCB98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DCB34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dcb34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DCB34 => {
                cyc += 10;
                n.cop0_tlb(1);
                n.r[11] = n.cop0_r32(5, cyc);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x2000)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) >> 1) as i32 as i64 as u64;
                n.r[12] = n.r[11] & n.r[4];
                let b_taken = n.r[12] != 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DCB68;
                } else {
                    cur_pc = 0x802DCB5C;
                }
            }
            0x802DCB5C => {
                cyc += 3;
                n.r[2] = n.cop0_r32(2, cyc);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802DCB6C;
                } else {
                    cur_pc = 0x802DCB68;
                }
            }
            0x802DCB68 => {
                cyc += 2;
                n.r[2] = n.cop0_r32(3, cyc);
                cur_pc = 0x802DCB6C;
            }
            0x802DCB6C => {
                cyc += 3;
                n.r[13] = n.r[2] & 0x2u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802DCB98;
                } else {
                    cur_pc = 0x802DCB78;
                }
            }
            0x802DCB78 => {
                cyc += 8;
                n.r[1] = 0x3FFF0000u64;
                n.r[1] = n.r[1] | 0xFFC0u64;
                n.r[2] = n.r[2] & n.r[1];
                n.r[2] = ((n.r[2] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = n.r[4] & n.r[11];
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802DCB9C;
                } else {
                    cur_pc = 0x802DCB98;
                }
            }
            0x802DCB98 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802DCB9C;
            }
            0x802DCB9C => {
                cyc += 3;
                n.cop0_w32(10, n.r[8] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DCBB0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), 0u32);
                n.cycles = cyc; n.pc = 0x802DCBD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dcbd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DCBD0 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.r[16] = if (0u64 as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[16] == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x73), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x802DCC2C;
                } else {
                    cur_pc = 0x802DCBF0;
                }
            }
            0x802DCBF0 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x73)) as u64;
                n.r[1] = 0x25u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x802DCC10;
                } else {
                    cur_pc = 0x802DCC00;
                }
            }
            0x802DCC00 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802DCC2C;
                } else {
                    cur_pc = 0x802DCC10;
                }
            }
            0x802DCC10 => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[10] as u32) as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[12] as u32);
                n.r[16] = if (0u64 as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[16] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x73), n.r[11] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DCBF0; return; }
                    cur_pc = 0x802DCBF0;
                } else {
                    cur_pc = 0x802DCC2C;
                }
            }
            0x802DCC2C => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCC88; return;
                } else {
                    cur_pc = 0x802DCC40;
                }
            }
            0x802DCC40 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[5] = n.r[15];
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DCC54u64;
                n.r[6] = n.r[14];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DCC54 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCC80; return;
                } else {
                    cur_pc = 0x802DCC64;
                }
            }
            0x802DCC64 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCC88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DCC80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dcc80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DCC80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3C8; return;
                } else {
                    cur_pc = 0x802DCC88;
                }
            }
            0x802DCC88 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x73)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802DCC9C;
                } else {
                    cur_pc = 0x802DCC94;
                }
            }
            0x802DCC94 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3C8; return;
                } else {
                    cur_pc = 0x802DCC9C;
                }
            }
            0x802DCC9C => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), 0u32);
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[14] as u32);
                n.r[5] = n.r8(n.r[14] as u32) as u64;
                n.r[31] = 0xFFFFFFFF802DCCC0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDE24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD94; return;
            }
            0x802DCCC0 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCD28; return;
                } else {
                    cur_pc = 0x802DCCD0;
                }
            }
            0x802DCCD0 => {
                cyc += 18;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDE24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x21D4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.r[13] = n.r[24] | n.r[12];
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[13] as u32);
                n.r[5] = n.r8(n.r[14] as u32) as u64;
                n.r[31] = 0xFFFFFFFF802DCD18u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDE24)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD94; return;
            }
            0x802DCD18 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DCCD0; return; }
                    cur_pc = 0x802DCCD0;
                } else {
                    n.cycles = cyc; n.pc = 0x802DCD28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dcd28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DCD28 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0x2Au64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x802DCD84;
                } else {
                    cur_pc = 0x802DCD3C;
                }
            }
            0x802DCD3C => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[24] = n.r[11] & n.r[1];
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[12] as u32);
                n.r[13] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x802DCD74;
                } else {
                    cur_pc = 0x802DCD60;
                }
            }
            0x802DCD60 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[15] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[15] as u32);
                n.r[25] = n.r[14] | 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[25] as u32);
                cur_pc = 0x802DCD74;
            }
            0x802DCD74 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCDF8; return;
                } else {
                    cur_pc = 0x802DCD84;
                }
            }
            0x802DCD84 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), 0u32);
                n.r[11] = n.r8(n.r[10] as u32) as u64;
                n.r[1] = if (n.r[11] as i64) < (48i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[11] as i64) < (58i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCDF8; return;
                } else {
                    cur_pc = 0x802DCD9C;
                }
            }
            0x802DCD9C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCDF8; return;
                } else {
                    cur_pc = 0x802DCDA4;
                }
            }
            0x802DCDA4 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (999i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCDD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DCDB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dcdb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DCDB4 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[24] as u32) as u64;
                n.r[15] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[25] as u32);
                cur_pc = 0x802DCDD4;
            }
            0x802DCDD4 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.r[1] = if (n.r[10] as i64) < (48i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[10] as i64) < (58i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802DCDF8;
                } else {
                    cur_pc = 0x802DCDF0;
                }
            }
            0x802DCDF0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCDA4; return;
                } else {
                    cur_pc = 0x802DCDF8;
                }
            }
            0x802DCDF8 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0x2Eu64;
                n.r[24] = n.r8(n.r[11] as u32) as u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x802DCE18;
                } else {
                    cur_pc = 0x802DCE0C;
                }
            }
            0x802DCE0C => {
                cyc += 3;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCED4; return;
                } else {
                    cur_pc = 0x802DCE18;
                }
            }
            0x802DCE18 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0x2Au64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u32);
                n.r[14] = n.r8(n.r[15] as u32) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCE60; return;
                } else {
                    cur_pc = 0x802DCE34;
                }
            }
            0x802DCE34 => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & n.r[1];
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[10] as u32);
                n.r[11] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCED4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DCE60; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dce60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DCE60 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), 0u32);
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                n.r[1] = if (n.r[13] as i64) < (48i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[13] as i64) < (58i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802DCED4;
                } else {
                    cur_pc = 0x802DCE78;
                }
            }
            0x802DCE78 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802DCED4;
                } else {
                    cur_pc = 0x802DCE80;
                }
            }
            0x802DCE80 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (999i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802DCEB0;
                } else {
                    cur_pc = 0x802DCE90;
                }
            }
            0x802DCE90 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[11] as u32);
                cur_pc = 0x802DCEB0;
            }
            0x802DCEB0 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.r[12] = n.r8(n.r[24] as u32) as u64;
                n.r[1] = if (n.r[12] as i64) < (48i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[12] as i64) < (58i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802DCED4;
                } else {
                    cur_pc = 0x802DCECC;
                }
            }
            0x802DCECC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DCE80; return; }
                    cur_pc = 0x802DCE80;
                } else {
                    cur_pc = 0x802DCED4;
                }
            }
            0x802DCED4 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDE20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DCEE8u64;
                n.r[5] = n.r8(n.r[13] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802DDD94; return;
            }
            0x802DCEE8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCF08; return;
                } else {
                    cur_pc = 0x802DCEF0;
                }
            }
            0x802DCEF0 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[25] as u32) as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCF0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DCF08; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dcf08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DCF08 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0xAC), 0u64 as u8);
                cur_pc = 0x802DCF0C;
            }
            0x802DCF0C => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xAC)) as u64;
                n.r[1] = 0x6Cu64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802DCF40;
                } else {
                    cur_pc = 0x802DCF1C;
                }
            }
            0x802DCF1C => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0x6Cu64;
                n.r[11] = n.r8(n.r[9] as u32) as u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802DCF40;
                } else {
                    cur_pc = 0x802DCF30;
                }
            }
            0x802DCF30 => {
                cyc += 5;
                n.r[15] = 0x4Cu64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xAC), n.r[15] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                cur_pc = 0x802DCF40;
            }
            0x802DCF40 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DCF58u64;
                n.r[6] = n.r8(n.r[12] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802DD3DC; return;
            }
            0x802DCF58 => {
                cyc += 17;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r[8] & 0x4u64;
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD038; return;
                } else {
                    cur_pc = 0x802DCF9C;
                }
            }
            0x802DCF9C => {
                cyc += 3;
                n.r[11] = if (0u64 as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD038; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DCFA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dcfa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DCFA8 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD038; return;
                } else {
                    cur_pc = 0x802DCFB0;
                }
            }
            0x802DCFB0 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802DCFCC;
                } else {
                    cur_pc = 0x802DCFC0;
                }
            }
            0x802DCFC0 => {
                cyc += 3;
                n.r[9] = 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802DCFD4;
                } else {
                    cur_pc = 0x802DCFCC;
                }
            }
            0x802DCFCC => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[24] as u32);
                cur_pc = 0x802DCFD4;
            }
            0x802DCFD4 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802DD024;
                } else {
                    cur_pc = 0x802DCFE0;
                }
            }
            0x802DCFE0 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77A0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DCFF8u64;
                n.r[6] = n.r[12];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DCFF8 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802DD01C;
                } else {
                    cur_pc = 0x802DD008;
                }
            }
            0x802DD008 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x802DD024;
                } else {
                    cur_pc = 0x802DD01C;
                }
            }
            0x802DD01C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3C8; return;
                } else {
                    cur_pc = 0x802DD024;
                }
            }
            0x802DD024 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) > 0;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DCFB0; return; }
                    cur_pc = 0x802DCFB0;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD038; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd038(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD038 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802DD084;
                } else {
                    cur_pc = 0x802DD044;
                }
            }
            0x802DD044 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DD058u64;
                n.r[6] = n.r[24];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DD058 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802DD07C;
                } else {
                    cur_pc = 0x802DD068;
                }
            }
            0x802DD068 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x802DD084;
                } else {
                    cur_pc = 0x802DD07C;
                }
            }
            0x802DD07C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3C8; return;
                } else {
                    cur_pc = 0x802DD084;
                }
            }
            0x802DD084 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[11] = if (0u64 as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD124; return;
                } else {
                    cur_pc = 0x802DD094;
                }
            }
            0x802DD094 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD124; return;
                } else {
                    cur_pc = 0x802DD09C;
                }
            }
            0x802DD09C => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802DD0B8;
                } else {
                    cur_pc = 0x802DD0AC;
                }
            }
            0x802DD0AC => {
                cyc += 3;
                n.r[9] = 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD0C0; return;
                } else {
                    cur_pc = 0x802DD0B8;
                }
            }
            0x802DD0B8 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802DD0C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd0c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD0C0 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802DD110;
                } else {
                    cur_pc = 0x802DD0CC;
                }
            }
            0x802DD0CC => {
                cyc += 6;
                n.r[6] = n.r[25];
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77C4)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DD0E4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DD0E4 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802DD108;
                } else {
                    cur_pc = 0x802DD0F4;
                }
            }
            0x802DD0F4 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x802DD110;
                } else {
                    cur_pc = 0x802DD108;
                }
            }
            0x802DD108 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3C8; return;
                } else {
                    cur_pc = 0x802DD110;
                }
            }
            0x802DD110 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) > 0;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD09C; return;
                } else {
                    cur_pc = 0x802DD124;
                }
            }
            0x802DD124 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD170; return;
                } else {
                    cur_pc = 0x802DD130;
                }
            }
            0x802DD130 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DD144u64;
                n.r[6] = n.r[9];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DD144 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD168; return;
                } else {
                    cur_pc = 0x802DD154;
                }
            }
            0x802DD154 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD168; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd168(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD168 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3C8; return;
                } else {
                    cur_pc = 0x802DD170;
                }
            }
            0x802DD170 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[10] = if (0u64 as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD210; return;
                } else {
                    cur_pc = 0x802DD180;
                }
            }
            0x802DD180 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD210; return;
                } else {
                    cur_pc = 0x802DD188;
                }
            }
            0x802DD188 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802DD1A4;
                } else {
                    cur_pc = 0x802DD198;
                }
            }
            0x802DD198 => {
                cyc += 3;
                n.r[15] = 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802DD1AC;
                } else {
                    cur_pc = 0x802DD1A4;
                }
            }
            0x802DD1A4 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                cur_pc = 0x802DD1AC;
            }
            0x802DD1AC => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD1FC; return;
                } else {
                    cur_pc = 0x802DD1B8;
                }
            }
            0x802DD1B8 => {
                cyc += 6;
                n.r[6] = n.r[25];
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77C4)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DD1D0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DD1D0 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD1F4; return;
                } else {
                    cur_pc = 0x802DD1E0;
                }
            }
            0x802DD1E0 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD1FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD1F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd1f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD1F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3C8; return;
                } else {
                    cur_pc = 0x802DD1FC;
                }
            }
            0x802DD1FC => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) > 0;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD188; return;
                } else {
                    cur_pc = 0x802DD210;
                }
            }
            0x802DD210 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802DD268;
                } else {
                    cur_pc = 0x802DD21C;
                }
            }
            0x802DD21C => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[6] = n.r[15];
                n.r[5] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DD23Cu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DD23C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802DD260;
                } else {
                    cur_pc = 0x802DD24C;
                }
            }
            0x802DD24C => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x802DD268;
                } else {
                    cur_pc = 0x802DD260;
                }
            }
            0x802DD260 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3C8; return;
                } else {
                    cur_pc = 0x802DD268;
                }
            }
            0x802DD268 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = if (0u64 as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD308; return;
                } else {
                    cur_pc = 0x802DD278;
                }
            }
            0x802DD278 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD308; return;
                } else {
                    cur_pc = 0x802DD280;
                }
            }
            0x802DD280 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD29C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD290; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd290(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD290 => {
                cyc += 3;
                n.r[9] = 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802DD2A4;
                } else {
                    cur_pc = 0x802DD29C;
                }
            }
            0x802DD29C => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                cur_pc = 0x802DD2A4;
            }
            0x802DD2A4 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802DD2F4;
                } else {
                    cur_pc = 0x802DD2B0;
                }
            }
            0x802DD2B0 => {
                cyc += 6;
                n.r[6] = n.r[25];
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77C4)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DD2C8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DD2C8 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802DD2EC;
                } else {
                    cur_pc = 0x802DD2D8;
                }
            }
            0x802DD2D8 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x802DD2F4;
                } else {
                    cur_pc = 0x802DD2EC;
                }
            }
            0x802DD2EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3C8; return;
                } else {
                    cur_pc = 0x802DD2F4;
                }
            }
            0x802DD2F4 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) > 0;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD280; return;
                } else {
                    cur_pc = 0x802DD308;
                }
            }
            0x802DD308 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[15] = n.r[9] & 0x4u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3B8; return;
                } else {
                    cur_pc = 0x802DD318;
                }
            }
            0x802DD318 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[24] = if (0u64 as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD328; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd328(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD328 => {
                cyc += 2;
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3B8; return;
                } else {
                    cur_pc = 0x802DD330;
                }
            }
            0x802DD330 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < 0x21u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802DD34C;
                } else {
                    cur_pc = 0x802DD340;
                }
            }
            0x802DD340 => {
                cyc += 3;
                n.r[14] = 0x20u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802DD354;
                } else {
                    cur_pc = 0x802DD34C;
                }
            }
            0x802DD34C => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                cur_pc = 0x802DD354;
            }
            0x802DD354 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802DD3A4;
                } else {
                    cur_pc = 0x802DD360;
                }
            }
            0x802DD360 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77A0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DD378u64;
                n.r[6] = n.r[8];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DD378 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802DD39C;
                } else {
                    cur_pc = 0x802DD388;
                }
            }
            0x802DD388 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802DD3A4;
                } else {
                    cur_pc = 0x802DD39C;
                }
            }
            0x802DD39C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD3C8; return;
                } else {
                    cur_pc = 0x802DD3A4;
                }
            }
            0x802DD3A4 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) > 0;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DD330; return; }
                    cur_pc = 0x802DD330;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD3B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd3b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD3B8 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DCBD0; return;
                } else {
                    cur_pc = 0x802DD3C8;
                }
            }
            0x802DD3C8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DD3DC => {
                cyc += 30;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.w32((n.r[14] as u32).wrapping_add(0x20), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[15] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x1C), n.r[19] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[18] = n.r[19];
                n.r[17] = n.r[18];
                n.w32((n.r[24] as u32).wrapping_add(0x18), n.r[18] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = n.r[17];
                n.w32((n.r[25] as u32).wrapping_add(0x14), n.r[17] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x10), n.r[16] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0xC), n.r[16] as u32);
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[1] = if (n.r[16] as i64) < (38i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD47C; return;
                } else {
                    cur_pc = 0x802DD454;
                }
            }
            0x802DD454 => {
                cyc += 4;
                n.r[10] = ((n.r[16] as u32).wrapping_add(0xFFFFFFBB)) as i32 as i64 as u64;
                n.r[1] = if n.r[10] < 0x34u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDCF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD464; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd464(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD464 => {
                cyc += 6;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[1] as u32).wrapping_sub(0x21BC)) as i32 as i64 as u64;
                let j_tgt = n.r[10] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DD47C => {
                cyc += 3;
                n.r[1] = 0x25u64;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDCC4; return;
                } else {
                    cur_pc = 0x802DD488;
                }
            }
            0x802DD488 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDCF0; return;
                } else {
                    cur_pc = 0x802DD490;
                }
            }
            0x802DD490 => {
                cyc += 20;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & n.r[1];
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[8] as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[14] as u32).wrapping_add(0xC), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDD18; return;
                } else {
                    cur_pc = 0x802DD4E0;
                }
            }
            0x802DD4E0 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x6Cu64;
                n.r[25] = n.r8((n.r[24] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD534; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD4F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd4f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD4F4 => {
                cyc += 16;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[9] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[8] = n.r[12] & n.r[1];
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r[14];
                n.r[24] = ((n.r[14] as i32) >> 31) as i64 as u64;
                n.w32(n.r[9] as u32, n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD5C0; return;
                } else {
                    cur_pc = 0x802DD534;
                }
            }
            0x802DD534 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x4Cu64;
                n.r[8] = n.r8((n.r[12] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD584; return;
                } else {
                    cur_pc = 0x802DD548;
                }
            }
            0x802DD548 => {
                cyc += 15;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF8u64;
                n.r[10] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = n.r[15] & n.r[1];
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[25] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[25] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD5C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD584; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd584(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD584 => {
                cyc += 16;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[10] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[11] = n.r[15] & n.r[1];
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[25] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[11] = n.r[12];
                n.r[10] = ((n.r[12] as i32) >> 31) as i64 as u64;
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[11] as u32);
                cur_pc = 0x802DD5C0;
            }
            0x802DD5C0 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x68u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x802DD5F8;
                } else {
                    cur_pc = 0x802DD5D4;
                }
            }
            0x802DD5D4 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[8] = n.r[15];
                n.r[24] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.r[13] = n.r[25];
                n.r[12] = ((n.r[25] as i32) >> 31) as i64 as u64;
                n.w32(n.r[9] as u32, n.r[12] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u32);
                cur_pc = 0x802DD5F8;
            }
            0x802DD5F8 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD644; return;
                } else {
                    cur_pc = 0x802DD60C;
                }
            }
            0x802DD60C => {
                cyc += 2;
                let b_taken = (n.r[14] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD61C; return;
                } else {
                    cur_pc = 0x802DD614;
                }
            }
            0x802DD614 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD644; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD61C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd61c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD61C => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = 0x2Du64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[11] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0xC), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD6B8; return;
                } else {
                    cur_pc = 0x802DD644;
                }
            }
            0x802DD644 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r[15] & 0x2u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802DD680;
                } else {
                    cur_pc = 0x802DD658;
                }
            }
            0x802DD658 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = 0x2Bu64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[8] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[13] as u32).wrapping_add(0xC), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD6B8; return;
                } else {
                    cur_pc = 0x802DD680;
                }
            }
            0x802DD680 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[15] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r[10] & 0x1u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD6B8; return;
                } else {
                    cur_pc = 0x802DD694;
                }
            }
            0x802DD694 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = 0x20u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[24] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0xC), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x802DD6B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd6b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD6B8 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[31] = 0xFFFFFFFF802DD6D8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2EC0; return;
            }
            0x802DD6D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDD18; return;
                } else {
                    cur_pc = 0x802DD6E0;
                }
            }
            0x802DD6E0 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x6Cu64;
                n.r[24] = n.r8((n.r[8] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x802DD734;
                } else {
                    cur_pc = 0x802DD6F4;
                }
            }
            0x802DD6F4 => {
                cyc += 16;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[12] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[9] = n.r[13] & n.r[1];
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[8] = ((n.r[10] as i32) >> 31) as i64 as u64;
                n.w32(n.r[24] as u32, n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD7C0; return;
                } else {
                    cur_pc = 0x802DD734;
                }
            }
            0x802DD734 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x4Cu64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD784; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD748; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd748(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD748 => {
                cyc += 15;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF8u64;
                n.r[25] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = n.r[15] & n.r[1];
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[9] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[9] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802DD7C0;
                } else {
                    cur_pc = 0x802DD784;
                }
            }
            0x802DD784 => {
                cyc += 16;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[15] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[10] = n.r[11] & n.r[1];
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[9] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r[24];
                n.r[12] = ((n.r[24] as i32) >> 31) as i64 as u64;
                n.w32(n.r[25] as u32, n.r[12] as u32);
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[13] as u32);
                cur_pc = 0x802DD7C0;
            }
            0x802DD7C0 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x68u64;
                n.r[11] = n.r8((n.r[15] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD7F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD7D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd7d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD7D4 => {
                cyc += 9;
                n.r[11] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[24] = 0x0u64;
                n.r[14] = n.r[11];
                n.r[8] = n.r[14] & 0xFFFFu64;
                n.r[25] = n.r[8];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[15] as u32, n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x802DD824;
                } else {
                    cur_pc = 0x802DD7F8;
                }
            }
            0x802DD7F8 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802DD824;
                } else {
                    cur_pc = 0x802DD808;
                }
            }
            0x802DD808 => {
                cyc += 8;
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[14] = 0x0u64;
                n.r[13] = n.r[11];
                n.r[15] = n.r[13];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                cur_pc = 0x802DD824;
            }
            0x802DD824 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0x8u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD89C; return;
                } else {
                    cur_pc = 0x802DD838;
                }
            }
            0x802DD838 => {
                cyc += 13;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = 0x30u64;
                n.r[1] = 0x78u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[12] as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0xC), n.r[9] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x58u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD874; return;
                } else {
                    cur_pc = 0x802DD86C;
                }
            }
            0x802DD86C => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD89C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD874; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd874(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD874 => {
                cyc += 11;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8(n.r[12] as u32, n.r[25] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0xC), n.r[9] as u32);
                cur_pc = 0x802DD89C;
            }
            0x802DD89C => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x8), n.r[8] as u32);
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[31] = 0xFFFFFFFF802DD8BCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2EC0; return;
            }
            0x802DD8BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDD18; return;
                } else {
                    cur_pc = 0x802DD8C4;
                }
            }
            0x802DD8C4 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x4Cu64;
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD968; return;
                } else {
                    cur_pc = 0x802DD8D8;
                }
            }
            0x802DD8D8 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[9] = n.r[15] & 0x1u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802DD904;
                } else {
                    cur_pc = 0x802DD8EC;
                }
            }
            0x802DD8EC => {
                cyc += 6;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFEA)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD958; return;
                } else {
                    cur_pc = 0x802DD904;
                }
            }
            0x802DD904 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[14] = n.r[8] & 0x2u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD930; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD918; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd918(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD918 => {
                cyc += 6;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DD954;
                } else {
                    cur_pc = 0x802DD930;
                }
            }
            0x802DD930 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF8u64;
                n.r[15] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[12] = n.r[13] & n.r[1];
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                cur_pc = 0x802DD954;
            }
            0x802DD954 => {
                cyc += 2;
                n.r[16] = n.r[17];
                cur_pc = 0x802DD958;
            }
            0x802DD958 => {
                cyc += 4;
                n.fpu_ldc1(4, (n.r[16] as u32).wrapping_sub(0x8));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_sdc1(4, n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD9F4; return;
                } else {
                    cur_pc = 0x802DD968;
                }
            }
            0x802DD968 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[25] = n.r[10] & 0x1u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x802DD994;
                } else {
                    cur_pc = 0x802DD97C;
                }
            }
            0x802DD97C => {
                cyc += 6;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[18] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFFFEA)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD9E8; return;
                } else {
                    cur_pc = 0x802DD994;
                }
            }
            0x802DD994 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[9] = n.r[24] & 0x2u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DD9C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DD9A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dd9a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DD9A8 => {
                cyc += 6;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[19] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DD9E4;
                } else {
                    cur_pc = 0x802DD9C0;
                }
            }
            0x802DD9C0 => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF8u64;
                n.r[10] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[11] = n.r[15] & n.r[1];
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[19] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                cur_pc = 0x802DD9E4;
            }
            0x802DD9E4 => {
                cyc += 2;
                n.r[18] = n.r[19];
                cur_pc = 0x802DD9E8;
            }
            0x802DD9E8 => {
                cyc += 4;
                n.fpu_ldc1(6, (n.r[18] as u32).wrapping_sub(0x8));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_sdc1(6, n.r[24] as u32);
                cur_pc = 0x802DD9F4;
            }
            0x802DD9F4 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = n.r16(n.r[14] as u32) as u64;
                n.r[8] = n.r[12] & 0x8000u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802DDA30;
                } else {
                    cur_pc = 0x802DDA08;
                }
            }
            0x802DDA08 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = 0x2Du64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[10] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDAA4; return;
                } else {
                    cur_pc = 0x802DDA30;
                }
            }
            0x802DDA30 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[12] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r[8] & 0x2u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDA6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DDA44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dda44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDA44 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = 0x2Bu64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[15] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[9] as u32).wrapping_add(0xC), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802DDAA4;
                } else {
                    cur_pc = 0x802DDA6C;
                }
            }
            0x802DDA6C => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r[14] & 0x1u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802DDAA4;
                } else {
                    cur_pc = 0x802DDA80;
                }
            }
            0x802DDA80 => {
                cyc += 10;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = 0x20u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[11] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0xC), n.r[9] as u32);
                cur_pc = 0x802DDAA4;
            }
            0x802DDAA4 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x8), n.r[10] as u32);
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[31] = 0xFFFFFFFF802DDAC4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E31C0; return;
            }
            0x802DDAC4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDD18; return;
                } else {
                    cur_pc = 0x802DDACC;
                }
            }
            0x802DDACC => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x68u64;
                n.r[11] = n.r8((n.r[15] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDB18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DDAE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ddae0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDAE0 => {
                cyc += 14;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[25] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[24] = n.r[9] & n.r[1];
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[10] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[16] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[15] as u32, n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDD18; return;
                } else {
                    cur_pc = 0x802DDB18;
                }
            }
            0x802DDB18 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x6Cu64;
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x802DDB64;
                } else {
                    cur_pc = 0x802DDB2C;
                }
            }
            0x802DDB2C => {
                cyc += 14;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[24] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & n.r[1];
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[16] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[11] as u32, n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDD18; return;
                } else {
                    cur_pc = 0x802DDB64;
                }
            }
            0x802DDB64 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x4Cu64;
                n.r[24] = n.r8((n.r[25] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDBBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DDB78; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ddb78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDB78 => {
                cyc += 17;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[24] = 0x0u64;
                n.r[13] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & n.r[1];
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[15] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[16] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r[11];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[13] as u32, n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDD18; return;
                } else {
                    cur_pc = 0x802DDBBC;
                }
            }
            0x802DDBBC => {
                cyc += 14;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & n.r[1];
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[11] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[16] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDD18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DDBF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ddbf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDBF4 => {
                cyc += 23;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[5] = 0x78u64;
                n.r[9] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & n.r[1];
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[15] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[25] = n.r[11];
                n.r[24] = ((n.r[11] as i32) >> 31) as i64 as u64;
                n.w32(n.r[9] as u32, n.r[24] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x8), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF802DDC50u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2EC0; return;
            }
            0x802DDC50 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDD18; return;
                } else {
                    cur_pc = 0x802DDC58;
                }
            }
            0x802DDC58 => {
                cyc += 15;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[15] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[24] = n.r[11] & n.r[1];
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[12] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DDC94u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ddc94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDC94 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x14), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[11] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802DDD18;
                } else {
                    cur_pc = 0x802DDCAC;
                }
            }
            0x802DDCAC => {
                cyc += 4;
                n.r[25] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802DDD18;
                } else {
                    cur_pc = 0x802DDCBC;
                }
            }
            0x802DDCBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x14), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x802DDD18;
                } else {
                    cur_pc = 0x802DDCC4;
                }
            }
            0x802DDCC4 => {
                cyc += 11;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = 0x25u64;
                n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[8] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0xC), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802DDD18;
                } else {
                    cur_pc = 0x802DDCF0;
                }
            }
            0x802DDCF0 => {
                cyc += 11;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.r[9] = n.r32((n.r[12] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8(n.r[14] as u32, n.r[24] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[15] as u32);
                cur_pc = 0x802DDD18;
            }
            0x802DDD18 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DDD40 => {
                cyc += 3;
                n.r[2] = n.r[4];
                let b_taken = n.r[6] == 0u64;
                n.r[3] = n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDD64; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DDD4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ddd4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDD4C => {
                cyc += 6;
                n.r[14] = n.r8(n.r[3] as u32) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[6] != 0u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x1), n.r[14] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DDD4C; return; }
                    cur_pc = 0x802DDD4C;
                } else {
                    cur_pc = 0x802DDD64;
                }
            }
            0x802DDD64 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[4];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DDD6C => {
                cyc += 4;
                n.r[14] = n.r8(n.r[4] as u32) as u64;
                n.r[3] = n.r[4];
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802DDD8C;
                } else {
                    cur_pc = 0x802DDD7C;
                }
            }
            0x802DDD7C => {
                cyc += 2;
                n.r[15] = n.r8((n.r[3] as u32).wrapping_add(0x1)) as u64;
                cur_pc = 0x802DDD80;
            }
            0x802DDD80 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.r[15] = n.r8((n.r[3] as u32).wrapping_add(0x1)) as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DDD80; return; }
                    cur_pc = 0x802DDD80;
                } else {
                    cur_pc = 0x802DDD8C;
                }
            }
            0x802DDD8C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[3] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DDD94 => {
                cyc += 5;
                n.r[3] = n.r8(n.r[4] as u32) as u64;
                n.r[14] = n.r[5] & 0xFFu64;
                n.r[2] = n.r[5] & 0xFFu64;
                let b_taken = n.r[14] == n.r[3];
                if b_taken {
                    n.r[2] = n.r[4];
                    n.cycles = cyc; n.pc = 0x802DDDCC; return;
                } else {
                    cur_pc = 0x802DDDA8;
                }
            }
            0x802DDDA8 => {
                cyc += 2;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.r[3] = n.r8((n.r[4] as u32).wrapping_add(0x1)) as u64;
                    n.cycles = cyc; n.pc = 0x802DDDBC; return;
                } else {
                    cur_pc = 0x802DDDB0;
                }
            }
            0x802DDDB0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DDDB8 => {
                cyc += 2;
                n.r[3] = n.r8((n.r[4] as u32).wrapping_add(0x1)) as u64;
                n.cycles = cyc; n.pc = 0x802DDDBC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dddbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDDBC => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DDDA8; return;
                } else {
                    cur_pc = 0x802DDDC8;
                }
            }
            0x802DDDC8 => {
                cyc += 2;
                n.r[2] = n.r[4];
                cur_pc = 0x802DDDCC;
            }
            0x802DDDCC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DDDE0 => {
                cyc += 4;
                n.r[2] = n.r[4];
                n.r[3] = n.r[5];
                let b_taken = (n.r[6] as i64) <= 0;
                n.r[7] = 0u64;
                if b_taken {
                    cur_pc = 0x802DDE4C;
                } else {
                    cur_pc = 0x802DDDF0;
                }
            }
            0x802DDDF0 => {
                cyc += 3;
                n.r[5] = n.r[6] & 0x3u64;
                let b_taken = n.r[5] == 0u64;
                n.r[4] = n.r[5];
                if b_taken {
                    cur_pc = 0x802DDE1C;
                } else {
                    cur_pc = 0x802DDDFC;
                }
            }
            0x802DDDFC => {
                cyc += 6;
                n.r[14] = n.r8(n.r[2] as u32) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[7];
                n.w8((n.r[3] as u32).wrapping_sub(0x1), n.r[14] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DDDFC; return; }
                    cur_pc = 0x802DDDFC;
                } else {
                    cur_pc = 0x802DDE14;
                }
            }
            0x802DDE14 => {
                cyc += 2;
                let b_taken = n.r[7] == n.r[6];
                if b_taken {
                    cur_pc = 0x802DDE4C;
                } else {
                    cur_pc = 0x802DDE1C;
                }
            }
            0x802DDE1C => {
                cyc += 12;
                n.r[15] = n.r8(n.r[2] as u32) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w8((n.r[3] as u32).wrapping_sub(0x4), n.r[15] as u8);
                n.r[24] = n.r8((n.r[2] as u32).wrapping_add(0x1)) as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w8((n.r[3] as u32).wrapping_sub(0x3), n.r[24] as u8);
                n.r[25] = n.r8((n.r[2] as u32).wrapping_sub(0x2)) as u64;
                n.w8((n.r[3] as u32).wrapping_sub(0x2), n.r[25] as u8);
                n.r[8] = n.r8((n.r[2] as u32).wrapping_sub(0x1)) as u64;
                let b_taken = n.r[7] != n.r[6];
                n.w8((n.r[3] as u32).wrapping_sub(0x1), n.r[8] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DDE1C; return; }
                    cur_pc = 0x802DDE1C;
                } else {
                    cur_pc = 0x802DDE4C;
                }
            }
            0x802DDE4C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DDE60 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[4] as u32, 0u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dde70(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDE70 => {
                cyc += 21;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[2] = ((n.r[6] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[5] as u32);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[5] as u32).wrapping_add(0x1)) as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x7), n.r[24] as u8);
                n.r[10] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[5] as u32) as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x9), n.r[9] as u8);
                n.r[13] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[5] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x8), n.r[12] as u8);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[5] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ddec4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDEC4 => {
                cyc += 32;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[2] = ((n.r[5] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = 0x40u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x6), 0u64 as u8);
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = 0x7Fu64;
                n.r[14] = 0x5u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0xA), 0u64 as u8);
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x7), n.r[8] as u8);
                n.r[12] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = 0xC8u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x9), n.r[11] as u8);
                n.r[15] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x8), n.r[14] as u8);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0xB), 0u64 as u8);
                n.r[10] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x4), n.r[8] as u16);
                n.r[11] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.fpu_swc1(4, (n.r[13] as u32).wrapping_add(0xC));
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DDF44 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.r[18] = n.r[4];
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[2] = n.r[5];
                n.r[17] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDF68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ddf68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDF68 => {
                cyc += 3;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.r[17] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DDF68; return; }
                    cur_pc = 0x802DDF68;
                } else {
                    cur_pc = 0x802DDF74;
                }
            }
            0x802DDF74 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[18] as u32).wrapping_add(0x34)) as u64;
                n.r[16] = 0u64;
                let b_taken = (n.r[14] as i64) <= 0;
                n.r[4] = n.r[18];
                if b_taken {
                    cur_pc = 0x802DDFB0;
                } else {
                    cur_pc = 0x802DDF84;
                }
            }
            0x802DDF84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DDF8Cu64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DDEC4; return;
            }
            0x802DDF8C => {
                cyc += 4;
                n.r[4] = n.r[18];
                n.r[5] = n.r[17];
                n.r[31] = 0xFFFFFFFF802DDF9Cu64;
                n.r[6] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DDE70; return;
            }
            0x802DDF9C => {
                cyc += 5;
                n.r[15] = n.r8((n.r[18] as u32).wrapping_add(0x34)) as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[4] = n.r[18];
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DDF84; return; }
                    cur_pc = 0x802DDF84;
                } else {
                    cur_pc = 0x802DDFB0;
                }
            }
            0x802DDFB0 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r[18];
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    cur_pc = 0x802DDFE4;
                } else {
                    cur_pc = 0x802DDFC4;
                }
            }
            0x802DDFC4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DDFCCu64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DDEC4; return;
            }
            0x802DDFCC => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r[18];
                n.r[6] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802DDFE0u64;
                n.r[5] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDE70; return;
            }
            0x802DDFE0 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x802DDFE4;
            }
            0x802DDFE4 => {
                cyc += 5;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ddff8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DDFF8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

