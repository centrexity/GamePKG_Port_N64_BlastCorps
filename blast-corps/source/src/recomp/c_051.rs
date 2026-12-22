// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8024CF6C {
            if v_pc < 0x8024C7F0 {
                if v_pc < 0x8024C414 {
                    if v_pc < 0x8024C1E4 {
                        if v_pc >= 0x8024C004 && v_pc <= 0x8024C098 { f_8024c004(n); }
                        else                         if v_pc >= 0x8024C0A4 && v_pc <= 0x8024C144 { f_8024c0a4(n); }
                        else                         if v_pc >= 0x8024C14C && v_pc <= 0x8024C1D4 { f_8024c14c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024C1E4 && v_pc <= 0x8024C268 { f_8024c1e4(n); }
                        else                         if v_pc >= 0x8024C280 && v_pc <= 0x8024C300 { f_8024c280(n); }
                        else                         if v_pc >= 0x8024C318 && v_pc <= 0x8024C3BC { f_8024c318(n); }
                        else                         if v_pc >= 0x8024C3C4 && v_pc <= 0x8024C404 { f_8024c3c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024C5B0 {
                        if v_pc >= 0x8024C414 && v_pc <= 0x8024C47C { f_8024c414(n); }
                        else                         if v_pc >= 0x8024C4B0 && v_pc <= 0x8024C4B0 { f_8024c4b0(n); }
                        else                         if v_pc >= 0x8024C530 && v_pc <= 0x8024C530 { f_8024c530(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024C5B0 && v_pc <= 0x8024C630 { f_8024c5b0(n); }
                        else                         if v_pc >= 0x8024C650 && v_pc <= 0x8024C6E4 { f_8024c650(n); }
                        else                         if v_pc >= 0x8024C6F8 && v_pc <= 0x8024C6F8 { f_8024c6f8(n); }
                        else                         if v_pc >= 0x8024C768 && v_pc <= 0x8024C7E8 { f_8024c768(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8024CB98 {
                    if v_pc < 0x8024C95C {
                        if v_pc >= 0x8024C7F0 && v_pc <= 0x8024C850 { f_8024c7f0(n); }
                        else                         if v_pc >= 0x8024C87C && v_pc <= 0x8024C8D4 { f_8024c87c(n); }
                        else                         if v_pc >= 0x8024C8DC && v_pc <= 0x8024C954 { f_8024c8dc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024C95C && v_pc <= 0x8024C9D4 { f_8024c95c(n); }
                        else                         if v_pc >= 0x8024C9DC && v_pc <= 0x8024CA80 { f_8024c9dc(n); }
                        else                         if v_pc >= 0x8024CA88 && v_pc <= 0x8024CAF8 { f_8024ca88(n); }
                        else                         if v_pc >= 0x8024CB00 && v_pc <= 0x8024CB50 { f_8024cb00(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024CDA0 {
                        if v_pc >= 0x8024CB98 && v_pc <= 0x8024CB98 { f_8024cb98(n); }
                        else                         if v_pc >= 0x8024CC18 && v_pc <= 0x8024CC18 { f_8024cc18(n); }
                        else                         if v_pc >= 0x8024CC84 && v_pc <= 0x8024CD04 { f_8024cc84(n); }
                        else                         if v_pc >= 0x8024CD20 && v_pc <= 0x8024CD20 { f_8024cd20(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024CDA0 && v_pc <= 0x8024CE20 { f_8024cda0(n); }
                        else                         if v_pc >= 0x8024CE30 && v_pc <= 0x8024CE30 { f_8024ce30(n); }
                        else                         if v_pc >= 0x8024CEB0 && v_pc <= 0x8024CF2C { f_8024ceb0(n); }
                        else                         if v_pc >= 0x8024CF38 && v_pc <= 0x8024CF64 { f_8024cf38(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8024D6CC {
                if v_pc < 0x8024D320 {
                    if v_pc < 0x8024D104 {
                        if v_pc >= 0x8024CF6C && v_pc <= 0x8024CFE4 { f_8024cf6c(n); }
                        else                         if v_pc >= 0x8024CFEC && v_pc <= 0x8024D08C { f_8024cfec(n); }
                        else                         if v_pc >= 0x8024D098 && v_pc <= 0x8024D0F0 { f_8024d098(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024D104 && v_pc <= 0x8024D104 { f_8024d104(n); }
                        else                         if v_pc >= 0x8024D184 && v_pc <= 0x8024D22C { f_8024d184(n); }
                        else                         if v_pc >= 0x8024D238 && v_pc <= 0x8024D2C8 { f_8024d238(n); }
                        else                         if v_pc >= 0x8024D2D8 && v_pc <= 0x8024D318 { f_8024d2d8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024D4A4 {
                        if v_pc >= 0x8024D320 && v_pc <= 0x8024D3A0 { f_8024d320(n); }
                        else                         if v_pc >= 0x8024D3A8 && v_pc <= 0x8024D410 { f_8024d3a8(n); }
                        else                         if v_pc >= 0x8024D41C && v_pc <= 0x8024D49C { f_8024d41c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024D4A4 && v_pc <= 0x8024D4A4 { f_8024d4a4(n); }
                        else                         if v_pc >= 0x8024D524 && v_pc <= 0x8024D594 { f_8024d524(n); }
                        else                         if v_pc >= 0x8024D5A4 && v_pc <= 0x8024D5A4 { f_8024d5a4(n); }
                        else                         if v_pc >= 0x8024D624 && v_pc <= 0x8024D6C4 { f_8024d624(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8024DB28 {
                    if v_pc < 0x8024D8C0 {
                        if v_pc >= 0x8024D6CC && v_pc <= 0x8024D764 { f_8024d6cc(n); }
                        else                         if v_pc >= 0x8024D770 && v_pc <= 0x8024D7F4 { f_8024d770(n); }
                        else                         if v_pc >= 0x8024D810 && v_pc <= 0x8024D8B8 { f_8024d810(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024D8C0 && v_pc <= 0x8024D944 { f_8024d8c0(n); }
                        else                         if v_pc >= 0x8024D960 && v_pc <= 0x8024D9D4 { f_8024d960(n); }
                        else                         if v_pc >= 0x8024D9E8 && v_pc <= 0x8024DA74 { f_8024d9e8(n); }
                        else                         if v_pc >= 0x8024DA84 && v_pc <= 0x8024DB20 { f_8024da84(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8024DD9C {
                        if v_pc >= 0x8024DB28 && v_pc <= 0x8024DBB0 { f_8024db28(n); }
                        else                         if v_pc >= 0x8024DBC0 && v_pc <= 0x8024DC5C { f_8024dbc0(n); }
                        else                         if v_pc >= 0x8024DC70 && v_pc <= 0x8024DCFC { f_8024dc70(n); }
                        else                         if v_pc >= 0x8024DD04 && v_pc <= 0x8024DD38 { f_8024dd04(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8024DD9C && v_pc <= 0x8024DE04 { f_8024dd9c(n); }
                        else                         if v_pc >= 0x8024DE18 && v_pc <= 0x8024DEB8 { f_8024de18(n); }
                        else                         if v_pc >= 0x8024DECC && v_pc <= 0x8024DF78 { f_8024decc(n); }
                        else                         if v_pc >= 0x8024DF80 && v_pc <= 0x8024DFF8 { f_8024df80(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8024C004 || nxt > 0x8024DFF8 { return; }
    }
}

pub fn f_8024c004(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C004 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024C00Cu64;
                n.cycles = cyc; n.pc = 0x80260DF0; return;
            }
            0x8024C00C => {
                cyc += 8;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 4, 0, 0);
                n.fpu_d(50, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8024C040;
                } else {
                    cur_pc = 0x8024C02C;
                }
            }
            0x8024C02C => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[8] = 0x28u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[10] as u32).wrapping_add(0x184), n.r[8] as u16);
                if b_taken {
                    cur_pc = 0x8024C050;
                } else {
                    cur_pc = 0x8024C040;
                }
            }
            0x8024C040 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[11] = 0x27u64;
                n.w16((n.r[9] as u32).wrapping_add(0x184), n.r[11] as u16);
                cur_pc = 0x8024C050;
            }
            0x8024C050 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024C058u64;
                n.r[4] = 0x800Du64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8024C058 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C060;
                }
            }
            0x8024C060 => {
                cyc += 14;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4456)) as u64;
                n.r[13] = n.r16(n.r[12] as u32) as u64;
                n.r[14] = 0x1u64;
                n.r[1] = 0x10000u64;
                n.r[1] = n.r[1] | 0x205u64;
                n.r[8] = ((n.r[14] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0xFFFFFE59)) as i32 as i64 as u64;
                n.r[10] = n.r[8] & n.r[1];
                n.r[25] = ((n.r[15] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.r[11] = n.r[25] ^ n.r[10];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C0F0; return;
                } else {
                    cur_pc = 0x8024C098;
                }
            }
            0x8024C098 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024C0A4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8164)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c0a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C0A4 => {
                cyc += 17;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4456)) as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[25] = ((n.r[8] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.r[10] = n.r[14] | n.r[25];
                n.w32((n.r[15] as u32).wrapping_add(0xF0), n.r[10] as u32);
                n.r[4] = 0x80u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8024C0E8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x8025BBE8; return;
            }
            0x8024C0E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C0F0;
                }
            }
            0x8024C0F0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024C0FCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8184)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024C0FC => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4456)) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[13] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[25] = ((n.r[14] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.r[10] = !(n.r[25] | 0u64);
                n.r[15] = n.r[8] & n.r[10];
                n.w32((n.r[13] as u32).wrapping_add(0xF0), n.r[15] as u32);
                n.r[4] = 0x40u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8024C144u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x8025BBE8; return;
            }
            0x8024C144 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024C14C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c14c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C14C => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[12] = n.r[9] | 0x80u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0xB0), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C164;
                }
            }
            0x8024C164 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x6u64;
                if b_taken {
                    cur_pc = 0x8024C198;
                } else {
                    cur_pc = 0x8024C178;
                }
            }
            0x8024C178 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0xDu64;
                if b_taken {
                    cur_pc = 0x8024C198;
                } else {
                    cur_pc = 0x8024C180;
                }
            }
            0x8024C180 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x58u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C208; return;
                } else {
                    cur_pc = 0x8024C188;
                }
            }
            0x8024C188 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C208; return;
                } else {
                    cur_pc = 0x8024C190;
                }
            }
            0x8024C190 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C198;
                }
            }
            0x8024C198 => {
                cyc += 9;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[6] = 0xFFFFFFFF802F0000u64;
                n.r[7] = 0xFFFFFFFF802F0000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x742C)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7428)) as u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7430)) as u64;
                n.r[31] = 0xFFFFFFFF8024C1BCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF81A4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024C1BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024C1C4u64;
                n.r[4] = 0x8000u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8024C1C4 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C1E4; return;
                } else {
                    cur_pc = 0x8024C1D4;
                }
            }
            0x8024C1D4 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024C1E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c1e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C1E4 => {
                cyc += 7;
                n.r[8] = 0x0u64;
                n.r[9] = 0x100u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF8024C200u64;
                n.r[4] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A45D4; return;
            }
            0x8024C200 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C208;
                }
            }
            0x8024C208 => {
                cyc += 9;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[6] = 0xFFFFFFFF802F0000u64;
                n.r[7] = 0xFFFFFFFF802F0000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x742C)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7428)) as u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7430)) as u64;
                n.r[31] = 0xFFFFFFFF8024C22Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF81C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024C22C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024C234u64;
                n.r[4] = 0x8001u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8024C234 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C23C;
                }
            }
            0x8024C23C => {
                cyc += 4;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[31] = 0xFFFFFFFF8024C24Cu64;
                n.cycles = cyc; n.pc = 0x80260D7C; return;
            }
            0x8024C24C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C254;
                }
            }
            0x8024C254 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024C260u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_sub(0x786C));
                n.cycles = cyc; n.pc = 0x80260D7C; return;
            }
            0x8024C260 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C268;
                }
            }
            0x8024C268 => {
                cyc += 6;
                n.r[10] = 0x0u64;
                n.r[11] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024C280; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c280(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C280 => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[24] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8024C2D0;
                } else {
                    cur_pc = 0x8024C2B0;
                }
            }
            0x8024C2B0 => {
                cyc += 6;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[11] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8024C2D0;
                } else {
                    cur_pc = 0x8024C2C8;
                }
            }
            0x8024C2C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8024C2D4;
                } else {
                    cur_pc = 0x8024C2D0;
                }
            }
            0x8024C2D0 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8024C2D4;
            }
            0x8024C2D4 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C330; return;
                } else {
                    cur_pc = 0x8024C2DC;
                }
            }
            0x8024C2DC => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x18u64;
                n.r[12] = n.r16(n.r[25] as u32) as u64;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x22u64;
                if b_taken {
                    cur_pc = 0x8024C300;
                } else {
                    cur_pc = 0x8024C2F0;
                }
            }
            0x8024C2F0 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0xFFFFu64;
                if b_taken {
                    cur_pc = 0x8024C300;
                } else {
                    cur_pc = 0x8024C2F8;
                }
            }
            0x8024C2F8 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C318; return;
                } else {
                    cur_pc = 0x8024C300;
                }
            }
            0x8024C300 => {
                cyc += 6;
                n.r[24] = 0x0u64;
                n.r[25] = 0x8000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024C318; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c318(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C318 => {
                cyc += 6;
                n.r[8] = 0x0u64;
                n.r[9] = 0x2000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C330;
                }
            }
            0x8024C330 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x18u64;
                n.r[13] = n.r16(n.r[15] as u32) as u64;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0x22u64;
                if b_taken {
                    cur_pc = 0x8024C354;
                } else {
                    cur_pc = 0x8024C344;
                }
            }
            0x8024C344 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0xFFFFu64;
                if b_taken {
                    cur_pc = 0x8024C354;
                } else {
                    cur_pc = 0x8024C34C;
                }
            }
            0x8024C34C => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024C36C;
                } else {
                    cur_pc = 0x8024C354;
                }
            }
            0x8024C354 => {
                cyc += 6;
                n.r[14] = 0x0u64;
                n.r[15] = 0x4000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[14] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C36C;
                }
            }
            0x8024C36C => {
                cyc += 6;
                n.r[10] = 0x0u64;
                n.r[11] = 0x2000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3E8; return;
                } else {
                    cur_pc = 0x8024C384;
                }
            }
            0x8024C384 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFu64;
                n.r[24] = n.r16(n.r[12] as u32) as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C3C4; return;
                } else {
                    cur_pc = 0x8024C398;
                }
            }
            0x8024C398 => {
                cyc += 9;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[6] = 0xFFFFFFFF802F0000u64;
                n.r[7] = 0xFFFFFFFF802F0000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x742C)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7428)) as u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7430)) as u64;
                n.r[31] = 0xFFFFFFFF8024C3BCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF81DC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024C3BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024C3C4u64;
                n.r[4] = 0x8001u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c3c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C3C4 => {
                cyc += 6;
                n.r[8] = 0x0u64;
                n.r[9] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x8024C3E8;
                } else {
                    cur_pc = 0x8024C3DC;
                }
            }
            0x8024C3DC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8024C3E8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF81F4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8024C3E8 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16(n.r[25] as u32, 0u64 as u16);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8024C404 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32(n.r[6] as u32, 0u32);
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[4];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c414(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C414 => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFE58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A8), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBC000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[31] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1AC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x17C), n.r[15] as u32);
                n.r[25] = n.r[25] | 0x6u64;
                n.w32((n.r[14] as u32).wrapping_add(0x48B0), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x17C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBC000000u64;
                n.r[11] = n.r[11] | 0x806u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x178), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x178)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[31] = 0xFFFFFFFF8024C47Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8024C47C => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x178)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBC000000u64;
                n.r[25] = n.r[25] | 0x406u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x174), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF8024C4B0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c4b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C4B0 => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[11] = 0x6000000u64;
                n.r[13] = 0x1000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x170), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x170)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x170)) as i32 as i64 as u64;
                n.r[9] = 0x1000000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[5] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBA000000u64;
                n.r[8] = n.r[8] | 0x1402u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0x300000u64;
                n.r[6] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x168), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8024C530; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c530(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C530 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB6000000u64;
                n.r[7] = 0x0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x164), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[25] = 0x1u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFE000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x160), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFF100000u64;
                n.r[25] = n.r[25] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x15C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024C5B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c5b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C5B0 => {
                cyc += 33;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x158), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFC0000u64;
                n.r[15] = n.r[15] | 0xFFFCu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF64F0000u64;
                n.r[8] = n.r[8] | 0xC3BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x150), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                cur_pc = 0x8024C630;
            }
            0x8024C630 => {
                cyc += 8;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024C650u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c650(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C650 => {
                cyc += 18;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x7868));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x7864));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.fpu_mtc1(4, 0u32);
                n.r[6] = 0x439F0000u64;
                n.r[6] = n.r[6] | 0x8000u64;
                n.r[5] = 0x0u64;
                n.r[7] = 0x436F0000u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF8024C698u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5114; return;
            }
            0x8024C698 => {
                cyc += 19;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x7860));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x785C));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.fpu_mtc1(16, 0u32);
                n.r[6] = 0x449F0000u64;
                n.r[7] = 0x446F0000u64;
                n.r[7] = n.r[7] | 0xC000u64;
                n.r[6] = n.r[6] | 0xE000u64;
                n.r[5] = 0x0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF8024C6E4u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5114; return;
            }
            0x8024C6E4 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[5] = ((n.r[11] as u32).wrapping_add(0x3C00)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024C6F8u64;
                n.r[6] = ((n.r[11] as u32).wrapping_add(0x180)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802507C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c6f8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C6F8 => {
                cyc += 28;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFF100000u64;
                n.r[15] = n.r[15] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7FB0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x4454)) as i16 as i64 as u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x180)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[7] = n.r16((n.r[7] as u32).wrapping_add(0x4452)) as i16 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024C768u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80271FD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c768(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C768 => {
                cyc += 26;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[9] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x1402u64;
                n.r[11] = 0x300000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0xDu64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0xEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C7F0; return;
                } else {
                    cur_pc = 0x8024C7D0;
                }
            }
            0x8024C7D0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0xFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C7F0; return;
                } else {
                    cur_pc = 0x8024C7D8;
                }
            }
            0x8024C7D8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x10u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C820; return;
                } else {
                    cur_pc = 0x8024C7E0;
                }
            }
            0x8024C7E0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x34u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C7F0; return;
                } else {
                    cur_pc = 0x8024C7E8;
                }
            }
            0x8024C7E8 => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C850; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024C7F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c7f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C7F0 => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF7000000u64;
                n.r[14] = 0xFFFFFFFFD55F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0xD55Fu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C87C; return;
                } else {
                    cur_pc = 0x8024C820;
                }
            }
            0x8024C820 => {
                cyc += 12;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF7000000u64;
                n.r[13] = 0x10510000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x1051u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C87C; return;
                } else {
                    cur_pc = 0x8024C850;
                }
            }
            0x8024C850 => {
                cyc += 12;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF7000000u64;
                n.r[9] = 0x10000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x138), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x1u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8024C87C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c87c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C87C => {
                cyc += 20;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[8] = 0xFFFFFFFFF64F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0xC3BCu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x130), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x180)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) > 0;
                if b_taken {
                    cur_pc = 0x8024C8D4;
                } else {
                    cur_pc = 0x8024C8CC;
                }
            }
            0x8024C8CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024C8DC; return;
                } else {
                    cur_pc = 0x8024C8D4;
                }
            }
            0x8024C8D4 => {
                cyc += 3;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x180)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024C8DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c8dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C8DC => {
                cyc += 31;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[11] = n.r[16] & 0x3FFu64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0x3840000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x10u64;
                n.r[13] = 0x2000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x3C00)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[8] = 0x3820000u64;
                n.r[8] = n.r[8] | 0x10u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0x2000000u64;
                cur_pc = 0x8024C954;
            }
            0x8024C954 => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8024C95C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c95c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C95C => {
                cyc += 31;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x3C10)) as i32 as i64 as u64;
                n.r[24] = 0x1030000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.r[14] = 0x2000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0x1010000u64;
                n.r[12] = n.r[12] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[15] = 0x2000000u64;
                cur_pc = 0x8024C9D4;
            }
            0x8024C9D4 => {
                cyc += 3;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024C9DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024c9dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024C9DC => {
                cyc += 31;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[9] = 0x1020000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x118), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[11] = 0x2000000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB4000000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x7F84)) as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                cur_pc = 0x8024CA54;
            }
            0x8024CA54 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x8024CA68;
                } else {
                    cur_pc = 0x8024CA5C;
                }
            }
            0x8024CA5C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CB00; return;
                } else {
                    cur_pc = 0x8024CA68;
                }
            }
            0x8024CA68 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x8024CA78;
                } else {
                    cur_pc = 0x8024CA70;
                }
            }
            0x8024CA70 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CAB0; return;
                } else {
                    cur_pc = 0x8024CA78;
                }
            }
            0x8024CA78 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CA88; return;
                } else {
                    cur_pc = 0x8024CA80;
                }
            }
            0x8024CA80 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CAB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024CA88; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ca88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CA88 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    cur_pc = 0x8024CA98;
                } else {
                    cur_pc = 0x8024CA90;
                }
            }
            0x8024CA90 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CB00; return;
                } else {
                    cur_pc = 0x8024CA98;
                }
            }
            0x8024CA98 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    cur_pc = 0x8024CAA8;
                } else {
                    cur_pc = 0x8024CAA0;
                }
            }
            0x8024CAA0 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CB00; return;
                } else {
                    cur_pc = 0x8024CAA8;
                }
            }
            0x8024CAA8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CB50; return;
                } else {
                    cur_pc = 0x8024CAB0;
                }
            }
            0x8024CAB0 => {
                cyc += 18;
                n.r[1] = 0x41200000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x7858));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0x3FAA0000u64;
                n.r[7] = n.r[7] | 0xAAABu64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x4438)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF807C)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024CAF8u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            0x8024CAF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CB98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024CB00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024cb00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CB00 => {
                cyc += 18;
                n.r[1] = 0x41200000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x7854));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0x3FAA0000u64;
                n.r[7] = n.r[7] | 0xAAABu64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x4438)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF807C)) as i32 as i64 as u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024CB48u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            0x8024CB48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CB98; return;
                } else {
                    cur_pc = 0x8024CB50;
                }
            }
            0x8024CB50 => {
                cyc += 18;
                n.r[1] = 0x41200000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x7850));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0x3FAA0000u64;
                n.r[7] = n.r[7] | 0xAAABu64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x4438)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF807C)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024CB98u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024cb98(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CB98 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.r[15] = n.r[15] | 0x602u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBC000000u64;
                n.r[9] = n.r[9] | 0x404u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[11] = 0x3u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0xC04u64;
                n.r[14] = 0x3u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBC000000u64;
                n.r[11] = n.r[11] | 0x1404u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8024CC18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024cc18(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CC18 => {
                cyc += 27;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[13] = 0xFFFDu64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBC000000u64;
                n.r[14] = n.r[14] | 0x1C04u64;
                n.w32((n.r[29] as u32).wrapping_add(0x104), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[9] = 0xFFFDu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[25] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF8024CC84u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7FA4)) as u64;
                n.cycles = cyc; n.pc = 0x8027F1F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024cc84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CC84 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBC000000u64;
                n.r[13] = n.r[13] | 0x2006u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4458)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[25] = n.r[24] & n.r[1];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB6000000u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[25] = 0x6000000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x8024CD04;
            }
            0x8024CD04 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024CD20u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7FD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024cd20(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CD20 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[13] = 0x6000000u64;
                n.r[24] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB6000000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x1920)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[11] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8024CDA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024cda0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CDA0 => {
                cyc += 15;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024CDDCu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7FC8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8024CDDC => {
                cyc += 17;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[8] = 0x6000000u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x191C)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CEE0; return;
                } else {
                    cur_pc = 0x8024CE20;
                }
            }
            0x8024CE20 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CEE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024CE30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ce30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CE30 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB6000000u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB7000000u64;
                n.r[15] = 0x100000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x2205u64;
                n.r[8] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[10] = 0x2000000u64;
                n.r[1] = 0x20000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x1410u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8024CEB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024ceb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CEB0 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x8024CEE0;
            }
            0x8024CEE0 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8024CF00;
                } else {
                    cur_pc = 0x8024CEF0;
                }
            }
            0x8024CEF0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CF38; return;
                } else {
                    cur_pc = 0x8024CEF8;
                }
            }
            0x8024CEF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CF6C; return;
                } else {
                    cur_pc = 0x8024CF00;
                }
            }
            0x8024CF00 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[10] = n.r[10] | 0x2806u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF8024CF2Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7820)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8024CF2C => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024CF6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024CF38; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024cf38(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CF38 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x2806u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF8024CF64u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7824)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8024CF64 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x8024CF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024cf6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CF6C => {
                cyc += 31;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.r[24] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[14] = 0x2205u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x1402u64;
                n.r[1] = 0xA4E0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFCFF0000u64;
                n.r[25] = n.r[25] | 0xFFFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFE0000u64;
                n.r[8] = n.r[8] | 0x793Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x8024CFE4;
            }
            0x8024CFE4 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8024CFEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024cfec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024CFEC => {
                cyc += 29;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[12] = 0x6000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = 0x2000000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[8] = 0u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & 0x440u64;
                if b_taken {
                    cur_pc = 0x8024D074;
                } else {
                    cur_pc = 0x8024D060;
                }
            }
            0x8024D060 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x8024D074;
                } else {
                    cur_pc = 0x8024D068;
                }
            }
            0x8024D068 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D074u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027C4C8; return;
            }
            0x8024D074 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024D07Cu64;
                n.cycles = cyc; n.pc = 0x802502EC; return;
            }
            0x8024D07C => {
                cyc += 4;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D08Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x8024E4F4; return;
            }
            0x8024D08C => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D098u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80258B78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d098(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D098 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D104; return;
                } else {
                    cur_pc = 0x8024D0A8;
                }
            }
            0x8024D0A8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x40u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D104; return;
                } else {
                    cur_pc = 0x8024D0BC;
                }
            }
            0x8024D0BC => {
                cyc += 7;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[13] & 0x440u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D104; return;
                } else {
                    cur_pc = 0x8024D0D8;
                }
            }
            0x8024D0D8 => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D104; return;
                } else {
                    cur_pc = 0x8024D0E0;
                }
            }
            0x8024D0E0 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4A84)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D104; return;
                } else {
                    cur_pc = 0x8024D0F0;
                }
            }
            0x8024D0F0 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D104u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80279EE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d104(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D104 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB6000000u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB7000000u64;
                n.r[15] = 0x100000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x2205u64;
                n.r[11] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[13] = 0x2000000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[1] = 0xA580u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8024D184; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d184(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D184 => {
                cyc += 19;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xA3A0u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[6] = ((n.r[11] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D1D0u64;
                n.r[7] = ((n.r[11] as u32).wrapping_add(0x11C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CEEFC; return;
            }
            0x8024D1D0 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[2] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D1E4u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8024E4F4; return;
            }
            0x8024D1E4 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43DC)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D200;
                } else {
                    cur_pc = 0x8024D1F4;
                }
            }
            0x8024D1F4 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D200u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024F520; return;
            }
            0x8024D200 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D20Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802701A8; return;
            }
            0x8024D20C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024D214u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80281E44; return;
            }
            0x8024D214 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D220u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028E9E4; return;
            }
            0x8024D220 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D22Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802917B0; return;
            }
            0x8024D22C => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D238u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80292EB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d238(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D238 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D244u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028CB30; return;
            }
            0x8024D244 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8024D264;
                } else {
                    cur_pc = 0x8024D254;
                }
            }
            0x8024D254 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x8024D298;
                } else {
                    cur_pc = 0x8024D25C;
                }
            }
            0x8024D25C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8024D2C8;
                } else {
                    cur_pc = 0x8024D264;
                }
            }
            0x8024D264 => {
                cyc += 10;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5770)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D28Cu64;
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8024D28C => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[2] as u32);
                if b_taken {
                    cur_pc = 0x8024D2C8;
                } else {
                    cur_pc = 0x8024D298;
                }
            }
            0x8024D298 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x6370)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D2C0u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8024D2C0 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                cur_pc = 0x8024D2C8;
            }
            0x8024D2C8 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[31] = 0xFFFFFFFF8024D2D8u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80288DF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d2d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D2D8 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[25] & 0x2u64;
                if b_taken {
                    cur_pc = 0x8024D2FC;
                } else {
                    cur_pc = 0x8024D2F4;
                }
            }
            0x8024D2F4 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D30C;
                } else {
                    cur_pc = 0x8024D2FC;
                }
            }
            0x8024D2FC => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7410)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8024D318;
                } else {
                    cur_pc = 0x8024D30C;
                }
            }
            0x8024D30C => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D318u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x8024FC2C; return;
            }
            0x8024D318 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024D320u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802976E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d320(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D320 => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB6000000u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB7000000u64;
                n.r[8] = 0x1u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[12] as u32);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[14] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8024D3A0;
            }
            0x8024D3A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024D3A8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7FC0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d3a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D3A8 => {
                cyc += 20;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = 0x6000000u64;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x1918)) as i32 as i64 as u64;
                n.r[14] = 0u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[25] & 0x2u64;
                if b_taken {
                    cur_pc = 0x8024D400;
                } else {
                    cur_pc = 0x8024D3F8;
                }
            }
            0x8024D3F8 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D410;
                } else {
                    cur_pc = 0x8024D400;
                }
            }
            0x8024D400 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7410)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D41C; return;
                } else {
                    cur_pc = 0x8024D410;
                }
            }
            0x8024D410 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D41Cu64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8024FC2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d41c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D41C => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB6000000u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB7000000u64;
                n.r[8] = 0x1u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[12] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[14] as u32);
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[12] as u32);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[14] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8024D49C;
            }
            0x8024D49C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024D4A4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7FB8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d4a4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D4A4 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = 0x6000000u64;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB6000000u64;
                n.r[1] = 0xA918u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x1914)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[24] = 0x100000u64;
                n.r[24] = n.r[24] | 0x2205u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[13] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024D524; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d524(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D524 => {
                cyc += 28;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = 0x2000000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D654; return;
                } else {
                    cur_pc = 0x8024D594;
                }
            }
            0x8024D594 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43D7)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D654; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024D5A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d5a4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D5A4 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB7000000u64;
                n.r[9] = 0x100000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x2205u64;
                n.r[24] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = 0x2000000u64;
                n.r[1] = 0x20000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x1478u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[12] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8024D624; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d624(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D624 => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x8024D654;
            }
            0x8024D654 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[25] & 0x2u64;
                if b_taken {
                    cur_pc = 0x8024D678;
                } else {
                    cur_pc = 0x8024D670;
                }
            }
            0x8024D670 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D688;
                } else {
                    cur_pc = 0x8024D678;
                }
            }
            0x8024D678 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7410)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8024D694;
                } else {
                    cur_pc = 0x8024D688;
                }
            }
            0x8024D688 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D694u64;
                n.r[5] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8024FC2C; return;
            }
            0x8024D694 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D6A0u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80295120; return;
            }
            0x8024D6A0 => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x20000000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x10u64;
                n.r[10] = n.r[8] & n.r[1];
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & 0x3905u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D6CC; return;
                } else {
                    cur_pc = 0x8024D6C4;
                }
            }
            0x8024D6C4 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D6DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024D6CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d6cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D6CC => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[31] = 0xFFFFFFFF8024D6DCu64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80280F34; return;
            }
            0x8024D6DC => {
                cyc += 5;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D6F0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8027F1F8; return;
            }
            0x8024D6F0 => {
                cyc += 4;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D700u64;
                n.r[6] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8024E4F4; return;
            }
            0x8024D700 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x43DC)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D71C;
                } else {
                    cur_pc = 0x8024D710;
                }
            }
            0x8024D710 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D71Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80266248; return;
            }
            0x8024D71C => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8024D73C;
                } else {
                    cur_pc = 0x8024D72C;
                }
            }
            0x8024D72C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D770; return;
                } else {
                    cur_pc = 0x8024D734;
                }
            }
            0x8024D734 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D7A0; return;
                } else {
                    cur_pc = 0x8024D73C;
                }
            }
            0x8024D73C => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[25] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x6F70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D764u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8024D764 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D7A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024D770; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d770(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D770 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[10] = 0x6000000u64;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1A4), n.r[9] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D798u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8024D798 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                cur_pc = 0x8024D7A0;
            }
            0x8024D7A0 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D7C0;
                } else {
                    cur_pc = 0x8024D7B0;
                }
            }
            0x8024D7B0 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[31] = 0xFFFFFFFF8024D7C0u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028273C; return;
            }
            0x8024D7C0 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4A68)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D810; return;
                } else {
                    cur_pc = 0x8024D7D0;
                }
            }
            0x8024D7D0 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & 0x104u64;
                if b_taken {
                    cur_pc = 0x8024D7F4;
                } else {
                    cur_pc = 0x8024D7EC;
                }
            }
            0x8024D7EC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D810; return;
                } else {
                    cur_pc = 0x8024D7F4;
                }
            }
            0x8024D7F4 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_add(0x4456)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D810u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80286C60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d810(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D810 => {
                cyc += 10;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0x20000000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r[10] & n.r[1];
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[1] = n.r[1] | 0x220Cu64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & n.r[1];
                if b_taken {
                    cur_pc = 0x8024D840;
                } else {
                    cur_pc = 0x8024D838;
                }
            }
            0x8024D838 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D854;
                } else {
                    cur_pc = 0x8024D840;
                }
            }
            0x8024D840 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D854u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80278324; return;
            }
            0x8024D854 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x8024D8B8;
                } else {
                    cur_pc = 0x8024D86C;
                }
            }
            0x8024D86C => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024D8B8;
                } else {
                    cur_pc = 0x8024D874;
                }
            }
            0x8024D874 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D8B8;
                } else {
                    cur_pc = 0x8024D884;
                }
            }
            0x8024D884 => {
                cyc += 13;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF8024D8B8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80276E50; return;
            }
            0x8024D8B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024D8C0u64;
                n.cycles = cyc; n.pc = 0x80259450; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d8c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D8C0 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4A6A)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D910;
                } else {
                    cur_pc = 0x8024D8D0;
                }
            }
            0x8024D8D0 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x104u64;
                if b_taken {
                    cur_pc = 0x8024D8F4;
                } else {
                    cur_pc = 0x8024D8EC;
                }
            }
            0x8024D8EC => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D910;
                } else {
                    cur_pc = 0x8024D8F4;
                }
            }
            0x8024D8F4 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_add(0x4456)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D910u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80287530; return;
            }
            0x8024D910 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4A6C)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D960; return;
                } else {
                    cur_pc = 0x8024D920;
                }
            }
            0x8024D920 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & 0x104u64;
                if b_taken {
                    cur_pc = 0x8024D944;
                } else {
                    cur_pc = 0x8024D93C;
                }
            }
            0x8024D93C => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024D960; return;
                } else {
                    cur_pc = 0x8024D944;
                }
            }
            0x8024D944 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_add(0x4456)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D960u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80287C68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d960(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D960 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[11] & 0x104u64;
                if b_taken {
                    cur_pc = 0x8024D984;
                } else {
                    cur_pc = 0x8024D97C;
                }
            }
            0x8024D97C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8024D994;
                } else {
                    cur_pc = 0x8024D984;
                }
            }
            0x8024D984 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x4456)) as u64;
                n.r[31] = 0xFFFFFFFF8024D994u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80282224; return;
            }
            0x8024D994 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[24] = n.r[25] & 0x1u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DB00; return;
                } else {
                    cur_pc = 0x8024D9A8;
                }
            }
            0x8024D9A8 => {
                cyc += 9;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[1] = n.r[1] | 0x30Cu64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x8024D9D4;
                } else {
                    cur_pc = 0x8024D9CC;
                }
            }
            0x8024D9CC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DB00; return;
                } else {
                    cur_pc = 0x8024D9D4;
                }
            }
            0x8024D9D4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x194)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024D9E8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x49F4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A378; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024d9e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024D9E8 => {
                cyc += 27;
                n.r[10] = 0x24u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x194)) as i32 as i64 as u64;
                n.w8(n.r[11] as u32, n.r[10] as u8);
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x7BD6)) as i16 as i64 as u64;
                n.r[12] = 0x118u64;
                n.r[13] = 0x12u64;
                n.r[25] = 0x14u64;
                n.r[24] = 0x14u64;
                n.r[14] = 0xFFu64;
                n.r[15] = 0xFFu64;
                n.r[8] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x194)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF8024DA54u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x8024DA54 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A44)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DB00; return;
                } else {
                    cur_pc = 0x8024DA64;
                }
            }
            0x8024DA64 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DB00; return;
                } else {
                    cur_pc = 0x8024DA74;
                }
            }
            0x8024DA74 => {
                cyc += 4;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x184)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024DA84u64;
                n.r[4] = n.r[10];
                n.cycles = cyc; n.pc = 0x8026A378; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024da84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024DA84 => {
                cyc += 31;
                n.r[12] = 0x24u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x184)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[12] as u8);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4A4E)) as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x4A4C)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x4A4A)) as i16 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4A48)) as u64;
                n.r[14] = 0x23u64;
                n.r[15] = 0x23u64;
                n.r[9] = 0xFFu64;
                n.r[11] = 0xFFu64;
                n.r[10] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x184)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF8024DB00u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x8024DB00 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x20000000u64;
                n.r[14] = n.r[24] & n.r[1];
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[25] & 0x104u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DB28; return;
                } else {
                    cur_pc = 0x8024DB20;
                }
            }
            0x8024DB20 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DBC0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024DB28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024db28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024DB28 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[8] = n.r[13] & 0x81u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8024DB5C;
                } else {
                    cur_pc = 0x8024DB3C;
                }
            }
            0x8024DB3C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x8024DB5C;
                } else {
                    cur_pc = 0x8024DB4C;
                }
            }
            0x8024DB4C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DBC0; return;
                } else {
                    cur_pc = 0x8024DB5C;
                }
            }
            0x8024DB5C => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[12] = 0u64;
                n.r[16] = 0x0u64;
                n.r[1] = 0x0u64;
                n.r[13] = n.r[11] & 0x100u64;
                n.r[16] = n.r[16] ^ n.r[13];
                n.r[1] = n.r[1] ^ n.r[12];
                n.r[16] = n.r[16] | n.r[1];
                n.r[16] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[10] = 0xFFFFFFFF80360000u64;
                let b_taken = n.r[16] != 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8024DBB0;
                } else {
                    cur_pc = 0x8024DB90;
                }
            }
            0x8024DB90 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[16] = n.r[24] ^ 0x4Du64;
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8024DBB0;
                } else {
                    cur_pc = 0x8024DBA8;
                }
            }
            0x8024DBA8 => {
                cyc += 3;
                n.r[16] = n.r[24] ^ 0x49u64;
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                cur_pc = 0x8024DBB0;
            }
            0x8024DBB0 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1A4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024DBC0u64;
                n.r[6] = n.r[16];
                n.cycles = cyc; n.pc = 0x80275478; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024dbc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024DBC0 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DBD8;
                }
            }
            0x8024DBD8 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DBE0;
                }
            }
            0x8024DBE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024DBE8u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x8024DBE8 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DBF0;
                }
            }
            0x8024DBF0 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0x20000000u64;
                n.r[1] = n.r[1] | 0x10u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r[8] & n.r[1];
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[1] = n.r[1] | 0x230Cu64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD9C; return;
                } else {
                    cur_pc = 0x8024DC1C;
                }
            }
            0x8024DC1C => {
                cyc += 2;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD9C; return;
                } else {
                    cur_pc = 0x8024DC24;
                }
            }
            0x8024DC24 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                n.divu(n.r[25] as u32, n.r[1] as u32);
                n.r[12] = n.hi;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.divu(n.r[13] as u32, n.r[1] as u32);
                n.r[24] = n.lo;
                n.r[1] = if n.r[24] < 0x15u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD9C; return;
                } else {
                    cur_pc = 0x8024DC5C;
                }
            }
            0x8024DC5C => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD9C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024DC70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024dc70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024DC70 => {
                cyc += 3;
                n.r[10] = 0u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & 0x2u64;
                if b_taken {
                    cur_pc = 0x8024DC84;
                } else {
                    cur_pc = 0x8024DC7C;
                }
            }
            0x8024DC7C => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8024DCB0;
                } else {
                    cur_pc = 0x8024DC84;
                }
            }
            0x8024DC84 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD9C; return;
                } else {
                    cur_pc = 0x8024DC94;
                }
            }
            0x8024DC94 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x6A12)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[25] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8024DCB0;
                } else {
                    cur_pc = 0x8024DCA8;
                }
            }
            0x8024DCA8 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD9C; return;
                } else {
                    cur_pc = 0x8024DCB0;
                }
            }
            0x8024DCB0 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1000u64;
                let b_taken = n.r[12] != n.r[1];
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8024DCE0;
                } else {
                    cur_pc = 0x8024DCC8;
                }
            }
            0x8024DCC8 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8024DCE0;
                } else {
                    cur_pc = 0x8024DCD0;
                }
            }
            0x8024DCD0 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x6B04)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD9C; return;
                } else {
                    cur_pc = 0x8024DCE0;
                }
            }
            0x8024DCE0 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & 0x1801u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD04; return;
                } else {
                    cur_pc = 0x8024DCFC;
                }
            }
            0x8024DCFC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD24; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024DD04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024dd04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024DD04 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4B81)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD9C; return;
                } else {
                    cur_pc = 0x8024DD24;
                }
            }
            0x8024DD24 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x2Fu64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DD9C; return;
                } else {
                    cur_pc = 0x8024DD38;
                }
            }
            0x8024DD38 => {
                cyc += 25;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[13] = 0x5Cu64;
                n.r[24] = 0xC4u64;
                n.r[14] = 0x1Au64;
                n.r[15] = 0x1Au64;
                n.r[8] = 0x1u64;
                n.r[9] = 0xFFu64;
                n.r[10] = 0xFFu64;
                n.r[11] = 0xFFu64;
                n.r[25] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF821C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF8024DD9Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024dd9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024DD9C => {
                cyc += 14;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x28u64;
                n.divu(n.r[12] as u32, n.r[1] as u32);
                n.r[13] = n.hi;
                n.r[24] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.divu(n.r[24] as u32, n.r[1] as u32);
                n.r[14] = n.lo;
                n.r[1] = if n.r[14] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DDD4;
                }
            }
            0x8024DDD4 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DF60; return;
                } else {
                    cur_pc = 0x8024DDE4;
                }
            }
            0x8024DDE4 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x20000000u64;
                let b_taken = n.r[8] != n.r[1];
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DE88; return;
                } else {
                    cur_pc = 0x8024DDFC;
                }
            }
            0x8024DDFC => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DE88; return;
                } else {
                    cur_pc = 0x8024DE04;
                }
            }
            0x8024DE04 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024DE88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024DE18; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024de18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024DE18 => {
                cyc += 26;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[11] = 0x18u64;
                n.r[25] = 0x14u64;
                n.r[12] = 0xFu64;
                n.r[13] = 0xFu64;
                n.r[24] = 0x1u64;
                n.r[14] = 0xFFu64;
                n.r[15] = 0xFFu64;
                n.r[8] = 0xFFu64;
                n.r[9] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x491C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8228)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF8024DE80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x8024DE80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DE88;
                }
            }
            0x8024DE88 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DEA0;
                }
            }
            0x8024DEA0 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DEA8;
                }
            }
            0x8024DEA8 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DEB8;
                }
            }
            0x8024DEB8 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024DECC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024decc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024DECC => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x43DB)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DEDC;
                }
            }
            0x8024DEDC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0xC28)) as u64;
                n.r[14] = n.r[24] & 0x2010u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DEF0;
                }
            }
            0x8024DEF0 => {
                cyc += 26;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[15] = 0x18u64;
                n.r[8] = 0x14u64;
                n.r[9] = 0xFu64;
                n.r[10] = 0xFu64;
                n.r[11] = 0x1u64;
                n.r[25] = 0xFFu64;
                n.r[12] = 0xFFu64;
                n.r[13] = 0xFFu64;
                n.r[24] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4938)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8240)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF8024DF58u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x8024DF58 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DF60;
                }
            }
            0x8024DF60 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    cur_pc = 0x8024DF78;
                }
            }
            0x8024DF78 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024DF80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024df80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024DF80 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AC1)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E000; return;
                } else {
                    cur_pc = 0x8024DF90;
                }
            }
            0x8024DF90 => {
                cyc += 26;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[9] = 0x18u64;
                n.r[10] = 0x14u64;
                n.r[11] = 0xFu64;
                n.r[25] = 0xFu64;
                n.r[12] = 0x1u64;
                n.r[13] = 0xFFu64;
                n.r[24] = 0xFFu64;
                n.r[14] = 0xFFu64;
                n.r[15] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4904)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8254)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1A8)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF8024DFF8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x80259CCC; return;
            }
            0x8024DFF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8024E068; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024E000; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

