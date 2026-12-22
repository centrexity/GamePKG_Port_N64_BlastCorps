// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8029AFEC {
            if v_pc < 0x8029A880 {
                if v_pc < 0x8029A440 {
                    if v_pc < 0x8029A228 {
                        if v_pc >= 0x8029A00C && v_pc <= 0x8029A0A4 { f_8029a00c(n); }
                        else                         if v_pc >= 0x8029A0BC && v_pc <= 0x8029A114 { f_8029a0bc(n); }
                        else                         if v_pc >= 0x8029A130 && v_pc <= 0x8029A174 { f_8029a130(n); }
                        else                         if v_pc >= 0x8029A1A8 && v_pc <= 0x8029A1A8 { f_8029a1a8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029A228 && v_pc <= 0x8029A2AC { f_8029a228(n); }
                        else                         if v_pc >= 0x8029A2C0 && v_pc <= 0x8029A32C { f_8029a2c0(n); }
                        else                         if v_pc >= 0x8029A340 && v_pc <= 0x8029A3AC { f_8029a340(n); }
                        else                         if v_pc >= 0x8029A3C0 && v_pc <= 0x8029A42C { f_8029a3c0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029A684 {
                        if v_pc >= 0x8029A440 && v_pc <= 0x8029A4AC { f_8029a440(n); }
                        else                         if v_pc >= 0x8029A4C0 && v_pc <= 0x8029A538 { f_8029a4c0(n); }
                        else                         if v_pc >= 0x8029A568 && v_pc <= 0x8029A5D4 { f_8029a568(n); }
                        else                         if v_pc >= 0x8029A5DC && v_pc <= 0x8029A670 { f_8029a5dc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029A684 && v_pc <= 0x8029A700 { f_8029a684(n); }
                        else                         if v_pc >= 0x8029A714 && v_pc <= 0x8029A7A0 { f_8029a714(n); }
                        else                         if v_pc >= 0x8029A7A8 && v_pc <= 0x8029A7E4 { f_8029a7a8(n); }
                        else                         if v_pc >= 0x8029A800 && v_pc <= 0x8029A800 { f_8029a800(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8029ACD0 {
                    if v_pc < 0x8029AAAC {
                        if v_pc >= 0x8029A880 && v_pc <= 0x8029A900 { f_8029a880(n); }
                        else                         if v_pc >= 0x8029A914 && v_pc <= 0x8029A998 { f_8029a914(n); }
                        else                         if v_pc >= 0x8029A9A4 && v_pc <= 0x8029A9F0 { f_8029a9a4(n); }
                        else                         if v_pc >= 0x8029AA10 && v_pc <= 0x8029AAA0 { f_8029aa10(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029AAAC && v_pc <= 0x8029AB30 { f_8029aaac(n); }
                        else                         if v_pc >= 0x8029AB4C && v_pc <= 0x8029ABD8 { f_8029ab4c(n); }
                        else                         if v_pc >= 0x8029ABEC && v_pc <= 0x8029AC60 { f_8029abec(n); }
                        else                         if v_pc >= 0x8029AC68 && v_pc <= 0x8029ACC8 { f_8029ac68(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029AE74 {
                        if v_pc >= 0x8029ACD0 && v_pc <= 0x8029AD4C { f_8029acd0(n); }
                        else                         if v_pc >= 0x8029AD58 && v_pc <= 0x8029ADAC { f_8029ad58(n); }
                        else                         if v_pc >= 0x8029ADB4 && v_pc <= 0x8029AE08 { f_8029adb4(n); }
                        else                         if v_pc >= 0x8029AE10 && v_pc <= 0x8029AE6C { f_8029ae10(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029AE74 && v_pc <= 0x8029AEBC { f_8029ae74(n); }
                        else                         if v_pc >= 0x8029AEC8 && v_pc <= 0x8029AF2C { f_8029aec8(n); }
                        else                         if v_pc >= 0x8029AF34 && v_pc <= 0x8029AF98 { f_8029af34(n); }
                        else                         if v_pc >= 0x8029AFA0 && v_pc <= 0x8029AFE8 { f_8029afa0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8029B6FC {
                if v_pc < 0x8029B358 {
                    if v_pc < 0x8029B1E8 {
                        if v_pc >= 0x8029AFEC && v_pc <= 0x8029B07C { f_8029afec(n); }
                        else                         if v_pc >= 0x8029B090 && v_pc <= 0x8029B104 { f_8029b090(n); }
                        else                         if v_pc >= 0x8029B10C && v_pc <= 0x8029B16C { f_8029b10c(n); }
                        else                         if v_pc >= 0x8029B174 && v_pc <= 0x8029B1DC { f_8029b174(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029B1E8 && v_pc <= 0x8029B240 { f_8029b1e8(n); }
                        else                         if v_pc >= 0x8029B248 && v_pc <= 0x8029B29C { f_8029b248(n); }
                        else                         if v_pc >= 0x8029B2A4 && v_pc <= 0x8029B2F8 { f_8029b2a4(n); }
                        else                         if v_pc >= 0x8029B300 && v_pc <= 0x8029B350 { f_8029b300(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029B4D4 {
                        if v_pc >= 0x8029B358 && v_pc <= 0x8029B3A4 { f_8029b358(n); }
                        else                         if v_pc >= 0x8029B3B4 && v_pc <= 0x8029B410 { f_8029b3b4(n); }
                        else                         if v_pc >= 0x8029B418 && v_pc <= 0x8029B47C { f_8029b418(n); }
                        else                         if v_pc >= 0x8029B484 && v_pc <= 0x8029B4CC { f_8029b484(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029B4D4 && v_pc <= 0x8029B53C { f_8029b4d4(n); }
                        else                         if v_pc >= 0x8029B57C && v_pc <= 0x8029B600 { f_8029b57c(n); }
                        else                         if v_pc >= 0x8029B614 && v_pc <= 0x8029B654 { f_8029b614(n); }
                        else                         if v_pc >= 0x8029B65C && v_pc <= 0x8029B6F0 { f_8029b65c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8029BB28 {
                    if v_pc < 0x8029B908 {
                        if v_pc >= 0x8029B6FC && v_pc <= 0x8029B770 { f_8029b6fc(n); }
                        else                         if v_pc >= 0x8029B774 && v_pc <= 0x8029B7EC { f_8029b774(n); }
                        else                         if v_pc >= 0x8029B7F0 && v_pc <= 0x8029B868 { f_8029b7f0(n); }
                        else                         if v_pc >= 0x8029B86C && v_pc <= 0x8029B904 { f_8029b86c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8029B908 && v_pc <= 0x8029B980 { f_8029b908(n); }
                        else                         if v_pc >= 0x8029B994 && v_pc <= 0x8029B994 { f_8029b994(n); }
                        else                         if v_pc >= 0x8029BA14 && v_pc <= 0x8029BA14 { f_8029ba14(n); }
                        else                         if v_pc >= 0x8029BA98 && v_pc <= 0x8029BB18 { f_8029ba98(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8029BD68 {
                        if v_pc >= 0x8029BB28 && v_pc <= 0x8029BBA0 { f_8029bb28(n); }
                        else                         if v_pc >= 0x8029BBA8 && v_pc <= 0x8029BC54 { f_8029bba8(n); }
                        else                         if v_pc >= 0x8029BC5C && v_pc <= 0x8029BCD0 { f_8029bc5c(n); }
                        else                         if v_pc >= 0x8029BCDC && v_pc <= 0x8029BD4C { f_8029bcdc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc < 0x8029BEB0 {
                            if v_pc >= 0x8029BD68 && v_pc <= 0x8029BDE8 { f_8029bd68(n); }
                            else                             if v_pc >= 0x8029BE00 && v_pc <= 0x8029BEA4 { f_8029be00(n); }
                            else { n.on_uncompiled(); return; }
                        } else {
                            if v_pc >= 0x8029BEB0 && v_pc <= 0x8029BF50 { f_8029beb0(n); }
                            else                             if v_pc >= 0x8029BF58 && v_pc <= 0x8029BFF0 { f_8029bf58(n); }
                            else                             if v_pc >= 0x8029BFF8 && v_pc <= 0x8029BFF8 { f_8029bff8(n); }
                            else { n.on_uncompiled(); return; }
                        }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8029A00C || nxt > 0x8029BFF8 { return; }
    }
}

pub fn f_8029a00c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A00C => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x2854)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029A024 => {
                cyc += 6;
                n.r[24] = 0x1000u64;
                n.r[25] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF8029A03Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802995F0; return;
            }
            0x8029A03C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A0F4; return;
                } else {
                    cur_pc = 0x8029A044;
                }
            }
            0x8029A044 => {
                cyc += 6;
                n.r[8] = 0x1000u64;
                n.r[9] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF8029A05Cu64;
                n.r[4] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802995F0; return;
            }
            0x8029A05C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A0F4; return;
                } else {
                    cur_pc = 0x8029A064;
                }
            }
            0x8029A064 => {
                cyc += 6;
                n.r[10] = 0x1000u64;
                n.r[11] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF8029A07Cu64;
                n.r[4] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802995F0; return;
            }
            0x8029A07C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A0F4; return;
                } else {
                    cur_pc = 0x8029A084;
                }
            }
            0x8029A084 => {
                cyc += 6;
                n.r[12] = 0x1000u64;
                n.r[13] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF8029A09Cu64;
                n.r[4] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802995F0; return;
            }
            0x8029A09C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A0F4; return;
                } else {
                    cur_pc = 0x8029A0A4;
                }
            }
            0x8029A0A4 => {
                cyc += 6;
                n.r[14] = 0x1000u64;
                n.r[15] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF8029A0BCu64;
                n.r[4] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802995F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a0bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A0BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029A0F4;
                } else {
                    cur_pc = 0x8029A0C4;
                }
            }
            0x8029A0C4 => {
                cyc += 6;
                n.r[24] = 0x1000u64;
                n.r[25] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF8029A0DCu64;
                n.r[4] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802995F0; return;
            }
            0x8029A0DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029A0F4;
                } else {
                    cur_pc = 0x8029A0E4;
                }
            }
            0x8029A0E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029A0ECu64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.cycles = cyc; n.pc = 0x801ECA50; return;
            }
            0x8029A0EC => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[3] as u32);
                cur_pc = 0x8029A0F4;
            }
            0x8029A0F4 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029A100u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x8029A100 => {
                cyc += 5;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD5E0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029A114u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8029A114 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a130(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A130 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[14] = 0x490000u64;
                n.r[15] = 0x490000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFA70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFFE90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[4] = n.r[15];
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF8029A174u64;
                n.r[7] = 0xCu64;
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x8029A174 => {
                cyc += 13;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6B10), n.r[8] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6B14), 0u64 as u16);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a1a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A1A8 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[4] as u32);
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBB000000u64;
                n.r[24] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x1301u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB9000000u64;
                n.r[11] = n.r[11] | 0x31Du64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = 0x500000u64;
                n.r[13] = n.r[13] | 0x4240u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8029A228; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a228(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A228 => {
                cyc += 29;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFC110000u64;
                n.r[25] = n.r[25] | 0x9623u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFF2F0000u64;
                n.r[9] = n.r[9] | 0xFFFFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x6B14)) as i16 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029A2AC;
                } else {
                    cur_pc = 0x8029A29C;
                }
            }
            0x8029A29C => {
                cyc += 4;
                n.r[13] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6B14), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A2C0; return;
                } else {
                    cur_pc = 0x8029A2AC;
                }
            }
            0x8029A2AC => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x6B14)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6B14), n.r[15] as u16);
                n.cycles = cyc; n.pc = 0x8029A2C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a2c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A2C0 => {
                cyc += 28;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFA000000u64;
                n.r[10] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x6B14)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFF00u64;
                n.r[11] = n.r[10] & 0xFFu64;
                n.r[12] = n.r[11] | n.r[1];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFD700000u64;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6B10)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF5700000u64;
                n.r[14] = 0x7080000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                cur_pc = 0x8029A32C;
            }
            0x8029A32C => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x200u64;
                n.r[8] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A340; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a340(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A340 => {
                cyc += 28;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = 0x77F0000u64;
                n.r[15] = n.r[15] | 0xF040u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF5680000u64;
                n.r[14] = n.r[14] | 0x4000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                cur_pc = 0x8029A3AC;
            }
            0x8029A3AC => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = 0x80000u64;
                n.r[24] = n.r[24] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A3C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a3c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A3C0 => {
                cyc += 28;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = 0x3F0000u64;
                n.r[12] = n.r[12] | 0xC03Cu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE4480000u64;
                n.r[24] = n.r[24] | 0x380u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = 0x80000u64;
                n.r[8] = n.r[8] | 0x340u64;
                cur_pc = 0x8029A42C;
            }
            0x8029A42C => {
                cyc += 6;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A440; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a440(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A440 => {
                cyc += 28;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB2000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = 0x4000000u64;
                n.r[9] = n.r[9] | 0x400u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBA000000u64;
                n.r[8] = n.r[8] | 0x1301u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                cur_pc = 0x8029A4AC;
            }
            0x8029A4AC => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0x80000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A4C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a4c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A4C0 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029A500 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFFFFFFFF11u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6B20), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_add(0x6B24), 0u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029A518 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                cur_pc = 0x8029A538;
            }
            0x8029A538 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[8] as u32);
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x1u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A574; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029A568; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a568(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A568 => {
                cyc += 3;
                n.r[11] = 0xA0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x8029A5B8;
                } else {
                    cur_pc = 0x8029A574;
                }
            }
            0x8029A574 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[14] = n.r[13] & 0x4u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8029A594;
                } else {
                    cur_pc = 0x8029A588;
                }
            }
            0x8029A588 => {
                cyc += 3;
                n.r[15] = 0x6Au64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8029A5B8;
                } else {
                    cur_pc = 0x8029A594;
                }
            }
            0x8029A594 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[8] = n.r[25] & 0x8u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8029A5B4;
                } else {
                    cur_pc = 0x8029A5A8;
                }
            }
            0x8029A5A8 => {
                cyc += 3;
                n.r[9] = 0xD5u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x8029A5B8;
                } else {
                    cur_pc = 0x8029A5B4;
                }
            }
            0x8029A5B4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x50), 0u32);
                cur_pc = 0x8029A5B8;
            }
            0x8029A5B8 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6B20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (-49i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[12] as i64) < (240i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A670; return;
                } else {
                    cur_pc = 0x8029A5D4;
                }
            }
            0x8029A5D4 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A670; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029A5DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a5dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A5DC => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[24] = n.r8((n.r[13] as u32).wrapping_add(0x5)) as u64;
                n.r[25] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[8] = n.r8((n.r[13] as u32).wrapping_add(0x4)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[11] as u32) as u64;
                n.r[5] = ((n.r[13] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[15] = n.r8((n.r[11] as u32).wrapping_add(0x1)) as u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x2)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x3)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.r[13] = n.r8((n.r[11] as u32).wrapping_add(0x5)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                cur_pc = 0x8029A65C;
            }
            0x8029A65C => {
                cyc += 5;
                n.r[8] = n.r8((n.r[11] as u32).wrapping_add(0x6)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                n.r[9] = n.r8((n.r[11] as u32).wrapping_add(0x7)) as u64;
                n.r[31] = 0xFFFFFFFF8029A670u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x8029A670 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x20u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A690; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029A684; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a684(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A684 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x26)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[24] as u32);
                cur_pc = 0x8029A690;
            }
            0x8029A690 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[8] = n.r[13] & 0x10u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8029A6B0;
                } else {
                    cur_pc = 0x8029A6A4;
                }
            }
            0x8029A6A4 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0x16)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[9] as u32);
                cur_pc = 0x8029A6B0;
            }
            0x8029A6B0 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x40u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8029A6D0;
                } else {
                    cur_pc = 0x8029A6C4;
                }
            }
            0x8029A6C4 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x11)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[24] as u32);
                cur_pc = 0x8029A6D0;
            }
            0x8029A6D0 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (82i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A538; return;
                } else {
                    cur_pc = 0x8029A6E4;
                }
            }
            0x8029A6E4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029A700;
                } else {
                    cur_pc = 0x8029A6F8;
                }
            }
            0x8029A6F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029A700u64;
                n.r[4] = 0x8036u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8029A700 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < 0x18Cu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A728; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029A714; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a714(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A714 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6B20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6B20), n.r[10] as u32);
                cur_pc = 0x8029A728;
            }
            0x8029A728 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8029A74C;
                } else {
                    cur_pc = 0x8029A738;
                }
            }
            0x8029A738 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6B24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6B24), n.r[12] as u32);
                cur_pc = 0x8029A74C;
            }
            0x8029A74C => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6B24)) as i32 as i64 as u64;
                n.r[1] = 0x7Du64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029A770;
                } else {
                    cur_pc = 0x8029A760;
                }
            }
            0x8029A760 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029A768u64;
                n.r[4] = 0x8037u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8029A768 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029A770u64;
                n.r[4] = 0x25u64;
                n.cycles = cyc; n.pc = 0x80260EE0; return;
            }
            0x8029A770 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF803A0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6B24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (126i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A7B8; return;
                } else {
                    cur_pc = 0x8029A784;
                }
            }
            0x8029A784 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A7B8; return;
                } else {
                    cur_pc = 0x8029A798;
                }
            }
            0x8029A798 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029A7A0u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x8029A7A0 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A7B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029A7A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a7a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A7A8 => {
                cyc += 4;
                n.r[4] = 0x2000u64;
                n.r[5] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8029A7B8u64;
                n.r[6] = 0x3F400000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x8029A7B8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029A7D0 => {
                cyc += 5;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029A7E4 => {
                cyc += 5;
                n.w32(n.r[29] as u32, n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a800(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A800 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[15]);
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[16]);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7410)) as i32 as i64 as u64;
                n.w16(n.r[15] as u32, 0u64 as u16);
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7412)) as i32 as i64 as u64;
                n.r[16] = 0xFFFu64;
                n.w16(n.r[15] as u32, n.r[16] as u16);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x73F0), n.r[2] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x73F4), n.r[3] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x73F8), n.r[4] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7811), n.r[6] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x742C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x742E), 0u64 as u8);
                n.r[15] = n.r8((n.r[28] as u32).wrapping_add(0xA0)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x742D), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x742F), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7801), n.r[11] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.cycles = cyc; n.pc = 0x8029A880; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a880(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A880 => {
                cyc += 22;
                n.w8((n.r[1] as u32).wrapping_add(0x7427), n.r[7] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7428), n.r[8] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7429), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7422), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x77FC), n.r[9] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7408)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[5] as u32);
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7424)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, 0u64 as u8);
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7425)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, 0u64 as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8060)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x8029A8E0;
                } else {
                    cur_pc = 0x8029A8D8;
                }
            }
            0x8029A8D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029A8E0u64;
                n.cycles = cyc; n.pc = 0x802BCC10; return;
            }
            0x8029A8E0 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                n.r[1] = 0xFFu64;
                if b_taken {
                    cur_pc = 0x8029A8F8;
                } else {
                    cur_pc = 0x8029A8E8;
                }
            }
            0x8029A8E8 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029A8F8;
                } else {
                    cur_pc = 0x8029A8F0;
                }
            }
            0x8029A8F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029A8F8u64;
                n.cycles = cyc; n.pc = 0x802BCC10; return;
            }
            0x8029A8F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029A900u64;
                n.cycles = cyc; n.pc = 0x802BCBD8; return;
            }
            0x8029A900 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a914(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A914 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x742E)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                let b_taken = n.r[8] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[14]);
                if b_taken {
                    cur_pc = 0x8029A95C;
                } else {
                    cur_pc = 0x8029A93C;
                }
            }
            0x8029A93C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x742D)) as u64;
                n.r[1] = if (n.r[8] as i64) < (201i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029A954;
                } else {
                    cur_pc = 0x8029A950;
                }
            }
            0x8029A950 => {
                cyc += 2;
                n.r[8] = 0xC8u64;
                cur_pc = 0x8029A954;
            }
            0x8029A954 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA0), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x8029A974;
                } else {
                    cur_pc = 0x8029A95C;
                }
            }
            0x8029A95C => {
                cyc += 4;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0xA0)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029A974;
                } else {
                    cur_pc = 0x8029A96C;
                }
            }
            0x8029A96C => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA0), n.r[8] as u8);
                cur_pc = 0x8029A974;
            }
            0x8029A974 => {
                cyc += 3;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x8029A998;
                } else {
                    cur_pc = 0x8029A980;
                }
            }
            0x8029A980 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8029A998;
                } else {
                    cur_pc = 0x8029A990;
                }
            }
            0x8029A990 => {
                cyc += 3;
                n.r[8] = 0xAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[8] as u16);
                cur_pc = 0x8029A998;
            }
            0x8029A998 => {
                cyc += 3;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029A9F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029A9A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029a9a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029A9A4 => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7410)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[9] as u32) as u64;
                n.r[8] = 0x800u64;
                n.r[14] = 0xFFFu64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8029A9C8;
                } else {
                    cur_pc = 0x8029A9C4;
                }
            }
            0x8029A9C4 => {
                cyc += 2;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029A9C8;
            }
            0x8029A9C8 => {
                cyc += 8;
                n.w16(n.r[9] as u32, n.r[11] as u16);
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7412)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[9] as u32) as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8029A9EC;
                } else {
                    cur_pc = 0x8029A9E8;
                }
            }
            0x8029A9E8 => {
                cyc += 2;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029A9EC;
            }
            0x8029A9EC => {
                cyc += 2;
                n.w16(n.r[9] as u32, n.r[11] as u16);
                cur_pc = 0x8029A9F0;
            }
            0x8029A9F0 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029aa10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AA10 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[15]);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[25]);
                n.w8((n.r[1] as u32).wrapping_add(0x742B), 0u64 as u8);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7300)) as i32 as i64 as u64;
                cur_pc = 0x8029AA58;
            }
            0x8029AA58 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[16] != n.r[24];
                if b_taken {
                    n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AA58; return; }
                    cur_pc = 0x8029AA58;
                } else {
                    cur_pc = 0x8029AA64;
                }
            }
            0x8029AA64 => {
                cyc += 4;
                n.r[11] = n.r8((n.r[15] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                n.r[5] = 0x0u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AB04; return;
                } else {
                    cur_pc = 0x8029AA74;
                }
            }
            0x8029AA74 => {
                cyc += 9;
                n.r[11] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as i32) >> 2) as i64 as u64;
                n.r[12] = ((n.r[12] as i32) >> 2) as i64 as u64;
                n.r[13] = ((n.r[13] as i32) >> 2) as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029AA98u64;
                n.r[14] = ((n.r[14] as i32) >> 2) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029AB88; return;
            }
            0x8029AA98 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AB04; return;
                } else {
                    cur_pc = 0x8029AAA0;
                }
            }
            0x8029AAA0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x6B30)) as i32 as i64 as u64;
                n.r[30] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029AAAC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029aaac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AAAC => {
                cyc += 4;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029AB04;
                } else {
                    cur_pc = 0x8029AABC;
                }
            }
            0x8029AABC => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AAAC; return; }
                    cur_pc = 0x8029AAAC;
                } else {
                    cur_pc = 0x8029AAC4;
                }
            }
            0x8029AAC4 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[16] != n.r[24];
                if b_taken {
                    n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AAAC; return; }
                    cur_pc = 0x8029AAAC;
                } else {
                    cur_pc = 0x8029AAD0;
                }
            }
            0x8029AAD0 => {
                cyc += 11;
                n.r[11] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as i32) >> 2) as i64 as u64;
                n.r[12] = ((n.r[12] as i32) >> 2) as i64 as u64;
                n.r[13] = ((n.r[13] as i32) >> 2) as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029AAFCu64;
                n.r[14] = ((n.r[14] as i32) >> 2) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029B02C; return;
            }
            0x8029AAFC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AAAC; return; }
                    cur_pc = 0x8029AAAC;
                } else {
                    cur_pc = 0x8029AB04;
                }
            }
            0x8029AB04 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7410)) as i32 as i64 as u64;
                n.r[3] = n.r16(n.r[3] as u32) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x8029AB30;
                } else {
                    cur_pc = 0x8029AB18;
                }
            }
            0x8029AB18 => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7412)) as i32 as i64 as u64;
                n.r[3] = n.r16(n.r[3] as u32) as u64;
                n.r[1] = 0xFFFu64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AB4C; return;
                } else {
                    cur_pc = 0x8029AB30;
                }
            }
            0x8029AB30 => {
                cyc += 8;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7425), n.r[8] as u8);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x740C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8029AB4C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ab4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AB4C => {
                cyc += 15;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029AB88 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[25]);
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[24]);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x59F0)) as i32 as i64 as u64;
                cur_pc = 0x8029ABCC;
            }
            0x8029ABCC => {
                cyc += 3;
                n.r[2] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AD24; return;
                } else {
                    cur_pc = 0x8029ABD8;
                }
            }
            0x8029ABD8 => {
                cyc += 5;
                n.r[3] = 0x1u64;
                n.r[3] = ((n.r[3] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.r[2] = n.r[2] & n.r[3];
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[25] = ((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029ABCC; return; }
                    cur_pc = 0x8029ABCC;
                } else {
                    n.cycles = cyc; n.pc = 0x8029ABEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029abec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029ABEC => {
                cyc += 4;
                n.r[2] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029AC0C;
                } else {
                    cur_pc = 0x8029ABFC;
                }
            }
            0x8029ABFC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF802F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[3];
                if b_taken {
                    n.r[25] = ((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x8029ABCC; return;
                } else {
                    cur_pc = 0x8029AC0C;
                }
            }
            0x8029AC0C => {
                cyc += 4;
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029AC34;
                } else {
                    cur_pc = 0x8029AC1C;
                }
            }
            0x8029AC1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AC24u64;
                n.cycles = cyc; n.pc = 0x802BD8C8; return;
            }
            0x8029AC24 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8029AC34;
                } else {
                    cur_pc = 0x8029AC2C;
                }
            }
            0x8029AC2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029ABCC; return;
                } else {
                    cur_pc = 0x8029AC34;
                }
            }
            0x8029AC34 => {
                cyc += 7;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                cur_pc = 0x8029AC4C;
            }
            0x8029AC4C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029ABCC; return;
                } else {
                    cur_pc = 0x8029AC54;
                }
            }
            0x8029AC54 => {
                cyc += 3;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[3] != n.r[2];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AC4C; return; }
                    cur_pc = 0x8029AC4C;
                } else {
                    cur_pc = 0x8029AC60;
                }
            }
            0x8029AC60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AC68u64;
                n.cycles = cyc; n.pc = 0x8029B514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ac68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AC68 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x8029AC4C; return;
                } else {
                    cur_pc = 0x8029AC70;
                }
            }
            0x8029AC70 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[17]);
                n.r[17] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x8029AC8C;
            }
            0x8029AC8C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029ACF0; return;
                } else {
                    cur_pc = 0x8029AC94;
                }
            }
            0x8029AC94 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x51)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AC8C; return; }
                    cur_pc = 0x8029AC8C;
                } else {
                    cur_pc = 0x8029ACA0;
                }
            }
            0x8029ACA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029ACA8u64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029ACA8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029ACE8; return;
                } else {
                    cur_pc = 0x8029ACB0;
                }
            }
            0x8029ACB0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029ACB8u64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029ACB8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029ACC0u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029ACC0 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AD0C; return;
                } else {
                    cur_pc = 0x8029ACC8;
                }
            }
            0x8029ACC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029ACD0u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029acd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029ACD0 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029AD0C;
                } else {
                    cur_pc = 0x8029ACD8;
                }
            }
            0x8029ACD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029ACE0u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x8029ACE0 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029AD0C;
                } else {
                    cur_pc = 0x8029ACE8;
                }
            }
            0x8029ACE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AC8C; return;
                } else {
                    cur_pc = 0x8029ACF0;
                }
            }
            0x8029ACF0 => {
                cyc += 7;
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AC4C; return;
                } else {
                    cur_pc = 0x8029AD0C;
                }
            }
            0x8029AD0C => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let b_taken = 0u64 == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029AD24;
                }
            }
            0x8029AD24 => {
                cyc += 6;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[16] = 0xFFFFFFFF80400000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFB8B0)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF9330)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                cur_pc = 0x8029AD38;
            }
            0x8029AD38 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029ADBC; return;
                } else {
                    cur_pc = 0x8029AD40;
                }
            }
            0x8029AD40 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x51)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AD38; return; }
                    cur_pc = 0x8029AD38;
                } else {
                    cur_pc = 0x8029AD4C;
                }
            }
            0x8029AD4C => {
                cyc += 3;
                n.r[1] = 0xC8u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AD6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029AD58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ad58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AD58 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r16((n.r[16] as u32).wrapping_add(0x52)) as u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x742A)) as u64;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x8029AD38; return;
                } else {
                    cur_pc = 0x8029AD6C;
                }
            }
            0x8029AD6C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AD74u64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029AD74 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029ADB4; return;
                } else {
                    cur_pc = 0x8029AD7C;
                }
            }
            0x8029AD7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AD84u64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029AD84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AD8Cu64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029AD8C => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029AD94;
                }
            }
            0x8029AD94 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AD9Cu64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x8029AD9C => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029ADA4;
                }
            }
            0x8029ADA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029ADACu64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x8029ADAC => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029ADB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029adb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029ADB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AD38; return;
                } else {
                    cur_pc = 0x8029ADBC;
                }
            }
            0x8029ADBC => {
                cyc += 6;
                n.r[17] = 0xFFFFFFFF803C0000u64;
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFD30C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x2CF8)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                cur_pc = 0x8029ADD0;
            }
            0x8029ADD0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AE28; return;
                } else {
                    cur_pc = 0x8029ADD8;
                }
            }
            0x8029ADD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029ADE0u64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029ADE0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AE20; return;
                } else {
                    cur_pc = 0x8029ADE8;
                }
            }
            0x8029ADE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029ADF0u64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029ADF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029ADF8u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029ADF8 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029AE00;
                }
            }
            0x8029AE00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AE08u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x8029AE08 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029AE10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ae10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AE10 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AE18u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x8029AE18 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029AE20;
                }
            }
            0x8029AE20 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029ADD0; return;
                } else {
                    cur_pc = 0x8029AE28;
                }
            }
            0x8029AE28 => {
                cyc += 6;
                n.r[17] = 0xFFFFFFFF803C0000u64;
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFD300)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF9890)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                cur_pc = 0x8029AE3C;
            }
            0x8029AE3C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AEB4; return;
                } else {
                    cur_pc = 0x8029AE44;
                }
            }
            0x8029AE44 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x51)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AE3C; return; }
                    cur_pc = 0x8029AE3C;
                } else {
                    cur_pc = 0x8029AE50;
                }
            }
            0x8029AE50 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x4F)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x8029AE64;
                } else {
                    cur_pc = 0x8029AE5C;
                }
            }
            0x8029AE5C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[24];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AE3C; return; }
                    cur_pc = 0x8029AE3C;
                } else {
                    cur_pc = 0x8029AE64;
                }
            }
            0x8029AE64 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AE6Cu64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029AE6C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AEAC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029AE74; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ae74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AE74 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AE7Cu64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029AE7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AE84u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029AE84 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029AE8C;
                }
            }
            0x8029AE8C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AE94u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x8029AE94 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029AE9C;
                }
            }
            0x8029AE9C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AEA4u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x8029AEA4 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029AEAC;
                }
            }
            0x8029AEAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AE3C; return;
                } else {
                    cur_pc = 0x8029AEB4;
                }
            }
            0x8029AEB4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AEBCu64;
                n.cycles = cyc; n.pc = 0x8029C284; return;
            }
            0x8029AEBC => {
                cyc += 3;
                n.r[1] = 0x9u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AF54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029AEC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029aec8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AEC8 => {
                cyc += 3;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7418)) as i32 as i64 as u64;
                cur_pc = 0x8029AED0;
            }
            0x8029AED0 => {
                cyc += 4;
                n.r[25] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AF54; return;
                } else {
                    cur_pc = 0x8029AEE0;
                }
            }
            0x8029AEE0 => {
                cyc += 8;
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFDE40)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x8029AEFC;
            }
            0x8029AEFC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AED0; return; }
                    cur_pc = 0x8029AED0;
                } else {
                    cur_pc = 0x8029AF04;
                }
            }
            0x8029AF04 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AF0Cu64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029AF0C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AF4C; return;
                } else {
                    cur_pc = 0x8029AF14;
                }
            }
            0x8029AF14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AF1Cu64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029AF1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AF24u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029AF24 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029AF2C;
                }
            }
            0x8029AF2C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AF34u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029af34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AF34 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029AF3C;
                }
            }
            0x8029AF3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AF44u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x8029AF44 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE0; return;
                } else {
                    cur_pc = 0x8029AF4C;
                }
            }
            0x8029AF4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AEFC; return;
                } else {
                    cur_pc = 0x8029AF54;
                }
            }
            0x8029AF54 => {
                cyc += 3;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7418)) as i32 as i64 as u64;
                cur_pc = 0x8029AF5C;
            }
            0x8029AF5C => {
                cyc += 4;
                n.r[25] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFE8; return;
                } else {
                    cur_pc = 0x8029AF6C;
                }
            }
            0x8029AF6C => {
                cyc += 8;
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFDCA8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x8029AF88;
            }
            0x8029AF88 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029AF5C; return; }
                    cur_pc = 0x8029AF5C;
                } else {
                    cur_pc = 0x8029AF90;
                }
            }
            0x8029AF90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AF98u64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029AF98 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFD8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029AFA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029afa0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AFA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AFA8u64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029AFA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AFB0u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029AFB0 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029AFE0;
                } else {
                    cur_pc = 0x8029AFB8;
                }
            }
            0x8029AFB8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AFC0u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x8029AFC0 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029AFE0;
                } else {
                    cur_pc = 0x8029AFC8;
                }
            }
            0x8029AFC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029AFD0u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x8029AFD0 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029AFE0;
                } else {
                    cur_pc = 0x8029AFD8;
                }
            }
            0x8029AFD8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AF88; return;
                } else {
                    cur_pc = 0x8029AFE0;
                }
            }
            0x8029AFE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029AFEC; return;
                } else {
                    cur_pc = 0x8029AFE8;
                }
            }
            0x8029AFE8 => {
                cyc += 2;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029AFEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029afec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029AFEC => {
                cyc += 16;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029B02C => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[25]);
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[24]);
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x59F0)) as i32 as i64 as u64;
                cur_pc = 0x8029B070;
            }
            0x8029B070 => {
                cyc += 3;
                n.r[2] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B1C0; return;
                } else {
                    cur_pc = 0x8029B07C;
                }
            }
            0x8029B07C => {
                cyc += 5;
                n.r[3] = 0x1u64;
                n.r[3] = ((n.r[3] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.r[2] = n.r[2] & n.r[3];
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[25] = ((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029B070; return; }
                    cur_pc = 0x8029B070;
                } else {
                    n.cycles = cyc; n.pc = 0x8029B090; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b090(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B090 => {
                cyc += 4;
                n.r[2] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029B0B0;
                } else {
                    cur_pc = 0x8029B0A0;
                }
            }
            0x8029B0A0 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF802F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[3];
                if b_taken {
                    n.r[25] = ((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x8029B070; return;
                } else {
                    cur_pc = 0x8029B0B0;
                }
            }
            0x8029B0B0 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029B0D8;
                } else {
                    cur_pc = 0x8029B0C0;
                }
            }
            0x8029B0C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B0C8u64;
                n.cycles = cyc; n.pc = 0x802BD8C8; return;
            }
            0x8029B0C8 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8029B0D8;
                } else {
                    cur_pc = 0x8029B0D0;
                }
            }
            0x8029B0D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B070; return;
                } else {
                    cur_pc = 0x8029B0D8;
                }
            }
            0x8029B0D8 => {
                cyc += 7;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                cur_pc = 0x8029B0F0;
            }
            0x8029B0F0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B070; return;
                } else {
                    cur_pc = 0x8029B0F8;
                }
            }
            0x8029B0F8 => {
                cyc += 3;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[3] != n.r[2];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029B0F0; return; }
                    cur_pc = 0x8029B0F0;
                } else {
                    cur_pc = 0x8029B104;
                }
            }
            0x8029B104 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B10Cu64;
                n.cycles = cyc; n.pc = 0x8029B514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b10c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B10C => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x8029B0F0; return;
                } else {
                    cur_pc = 0x8029B114;
                }
            }
            0x8029B114 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[17]);
                n.r[17] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x8029B130;
            }
            0x8029B130 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B1A4; return;
                } else {
                    cur_pc = 0x8029B138;
                }
            }
            0x8029B138 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x51)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029B130; return; }
                    cur_pc = 0x8029B130;
                } else {
                    cur_pc = 0x8029B144;
                }
            }
            0x8029B144 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B14Cu64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029B14C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B18C; return;
                } else {
                    cur_pc = 0x8029B154;
                }
            }
            0x8029B154 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B15Cu64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029B15C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B164u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029B164 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B194; return;
                } else {
                    cur_pc = 0x8029B16C;
                }
            }
            0x8029B16C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B174u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b174(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B174 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B194;
                } else {
                    cur_pc = 0x8029B17C;
                }
            }
            0x8029B17C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B184u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x8029B184 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B194;
                } else {
                    cur_pc = 0x8029B18C;
                }
            }
            0x8029B18C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B130; return;
                } else {
                    cur_pc = 0x8029B194;
                }
            }
            0x8029B194 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B19Cu64;
                n.cycles = cyc; n.pc = 0x8029B614; return;
            }
            0x8029B19C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B130; return;
                } else {
                    cur_pc = 0x8029B1A4;
                }
            }
            0x8029B1A4 => {
                cyc += 7;
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B0F0; return;
                } else {
                    cur_pc = 0x8029B1C0;
                }
            }
            0x8029B1C0 => {
                cyc += 6;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[16] = 0xFFFFFFFF80400000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFB8B0)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF9330)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                cur_pc = 0x8029B1D4;
            }
            0x8029B1D4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B268; return;
                } else {
                    cur_pc = 0x8029B1DC;
                }
            }
            0x8029B1DC => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x51)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029B1D4; return; }
                    cur_pc = 0x8029B1D4;
                } else {
                    n.cycles = cyc; n.pc = 0x8029B1E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b1e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B1E8 => {
                cyc += 3;
                n.r[1] = 0xC8u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029B208;
                } else {
                    cur_pc = 0x8029B1F4;
                }
            }
            0x8029B1F4 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r16((n.r[16] as u32).wrapping_add(0x52)) as u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x742A)) as u64;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x8029B1D4; return;
                } else {
                    cur_pc = 0x8029B208;
                }
            }
            0x8029B208 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B210u64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029B210 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B250; return;
                } else {
                    cur_pc = 0x8029B218;
                }
            }
            0x8029B218 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B220u64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029B220 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B228u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029B228 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B258; return;
                } else {
                    cur_pc = 0x8029B230;
                }
            }
            0x8029B230 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B238u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x8029B238 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B258; return;
                } else {
                    cur_pc = 0x8029B240;
                }
            }
            0x8029B240 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B248u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b248(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B248 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B258;
                } else {
                    cur_pc = 0x8029B250;
                }
            }
            0x8029B250 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B1D4; return;
                } else {
                    cur_pc = 0x8029B258;
                }
            }
            0x8029B258 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B260u64;
                n.cycles = cyc; n.pc = 0x8029B614; return;
            }
            0x8029B260 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B1D4; return;
                } else {
                    cur_pc = 0x8029B268;
                }
            }
            0x8029B268 => {
                cyc += 6;
                n.r[17] = 0xFFFFFFFF803C0000u64;
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFD30C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x2CF8)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                cur_pc = 0x8029B27C;
            }
            0x8029B27C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B2E4; return;
                } else {
                    cur_pc = 0x8029B284;
                }
            }
            0x8029B284 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B28Cu64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029B28C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B2CC; return;
                } else {
                    cur_pc = 0x8029B294;
                }
            }
            0x8029B294 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B29Cu64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029B29C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B2A4u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b2a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B2A4 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B2D4;
                } else {
                    cur_pc = 0x8029B2AC;
                }
            }
            0x8029B2AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B2B4u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x8029B2B4 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B2D4;
                } else {
                    cur_pc = 0x8029B2BC;
                }
            }
            0x8029B2BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B2C4u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x8029B2C4 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B2D4;
                } else {
                    cur_pc = 0x8029B2CC;
                }
            }
            0x8029B2CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B27C; return;
                } else {
                    cur_pc = 0x8029B2D4;
                }
            }
            0x8029B2D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B2DCu64;
                n.cycles = cyc; n.pc = 0x8029BB28; return;
            }
            0x8029B2DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B27C; return;
                } else {
                    cur_pc = 0x8029B2E4;
                }
            }
            0x8029B2E4 => {
                cyc += 6;
                n.r[17] = 0xFFFFFFFF803C0000u64;
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFD300)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFF9890)) as i32 as i64 as u64;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                cur_pc = 0x8029B2F8;
            }
            0x8029B2F8 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B388; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029B300; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b300(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B300 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x51)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x8029B2F8; return;
                } else {
                    cur_pc = 0x8029B30C;
                }
            }
            0x8029B30C => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x4F)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x8029B320;
                } else {
                    cur_pc = 0x8029B318;
                }
            }
            0x8029B318 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[24];
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x8029B2F8; return;
                } else {
                    cur_pc = 0x8029B320;
                }
            }
            0x8029B320 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B328u64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029B328 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B368; return;
                } else {
                    cur_pc = 0x8029B330;
                }
            }
            0x8029B330 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B338u64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029B338 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B340u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029B340 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B370; return;
                } else {
                    cur_pc = 0x8029B348;
                }
            }
            0x8029B348 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B350u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x8029B350 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B370; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029B358; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b358(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B358 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B360u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x8029B360 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B370;
                } else {
                    cur_pc = 0x8029B368;
                }
            }
            0x8029B368 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B2F8; return;
                } else {
                    cur_pc = 0x8029B370;
                }
            }
            0x8029B370 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B378u64;
                n.cycles = cyc; n.pc = 0x8029B614; return;
            }
            0x8029B378 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B380u64;
                n.cycles = cyc; n.pc = 0x8029B5B8; return;
            }
            0x8029B380 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B2F8; return;
                } else {
                    cur_pc = 0x8029B388;
                }
            }
            0x8029B388 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B390u64;
                n.cycles = cyc; n.pc = 0x8029C284; return;
            }
            0x8029B390 => {
                cyc += 3;
                n.r[1] = 0x9u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B438; return;
                } else {
                    cur_pc = 0x8029B39C;
                }
            }
            0x8029B39C => {
                cyc += 3;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7418)) as i32 as i64 as u64;
                cur_pc = 0x8029B3A4;
            }
            0x8029B3A4 => {
                cyc += 4;
                n.r[25] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B438; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029B3B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b3b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B3B4 => {
                cyc += 8;
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFDE40)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x8029B3D0;
            }
            0x8029B3D0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B3A4; return;
                } else {
                    cur_pc = 0x8029B3D8;
                }
            }
            0x8029B3D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B3E0u64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029B3E0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B420; return;
                } else {
                    cur_pc = 0x8029B3E8;
                }
            }
            0x8029B3E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B3F0u64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029B3F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B3F8u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029B3F8 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B428; return;
                } else {
                    cur_pc = 0x8029B400;
                }
            }
            0x8029B400 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B408u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x8029B408 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B428; return;
                } else {
                    cur_pc = 0x8029B410;
                }
            }
            0x8029B410 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B418u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b418(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B418 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B428;
                } else {
                    cur_pc = 0x8029B420;
                }
            }
            0x8029B420 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B3D0; return;
                } else {
                    cur_pc = 0x8029B428;
                }
            }
            0x8029B428 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B430u64;
                n.cycles = cyc; n.pc = 0x8029B614; return;
            }
            0x8029B430 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B3D0; return;
                } else {
                    cur_pc = 0x8029B438;
                }
            }
            0x8029B438 => {
                cyc += 3;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7418)) as i32 as i64 as u64;
                cur_pc = 0x8029B440;
            }
            0x8029B440 => {
                cyc += 4;
                n.r[25] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B4D4; return;
                } else {
                    cur_pc = 0x8029B450;
                }
            }
            0x8029B450 => {
                cyc += 8;
                n.r[16] = 0xFFFFFFFF803C0000u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFDCA8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x8029B46C;
            }
            0x8029B46C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029B440; return; }
                    cur_pc = 0x8029B440;
                } else {
                    cur_pc = 0x8029B474;
                }
            }
            0x8029B474 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B47Cu64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x8029B47C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B4BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029B484; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b484(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B484 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B48Cu64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x8029B48C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B494u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x8029B494 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B4C4;
                } else {
                    cur_pc = 0x8029B49C;
                }
            }
            0x8029B49C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B4A4u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x8029B4A4 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B4C4;
                } else {
                    cur_pc = 0x8029B4AC;
                }
            }
            0x8029B4AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B4B4u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x8029B4B4 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B4C4;
                } else {
                    cur_pc = 0x8029B4BC;
                }
            }
            0x8029B4BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B46C; return;
                } else {
                    cur_pc = 0x8029B4C4;
                }
            }
            0x8029B4C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B4CCu64;
                n.cycles = cyc; n.pc = 0x8029B614; return;
            }
            0x8029B4CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B46C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029B4D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b4d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B4D4 => {
                cyc += 16;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029B514 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[10]);
                cur_pc = 0x8029B53C;
            }
            0x8029B53C => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.r[6] = n.r32((n.r[16] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[16] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[16] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[2] = n.r[11];
                n.r[3] = n.r[12];
                n.r[4] = n.r[13];
                n.r[5] = n.r[14];
                n.r[6] = ((n.r[6] as i32) >> 2) as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 2) as i64 as u64;
                n.r[8] = ((n.r[8] as i32) >> 2) as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029B57Cu64;
                n.r[9] = ((n.r[9] as i32) >> 2) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b57c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B57C => {
                cyc += 15;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r[10];
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029B5B8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x4F)) as u64;
                n.r[1] = 0x7u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029B600;
                } else {
                    cur_pc = 0x8029B5D4;
                }
            }
            0x8029B5D4 => {
                cyc += 8;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x742B), n.r[2] as u8);
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7430)) as u64;
                n.r[1] = if (n.r[2] as i64) < (201i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8029B600;
                } else {
                    cur_pc = 0x8029B5F4;
                }
            }
            0x8029B5F4 => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7430), n.r[2] as u8);
                cur_pc = 0x8029B600;
            }
            0x8029B600 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b614(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B614 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.r[31] = 0xFFFFFFFF8029B63Cu64;
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.cycles = cyc; n.pc = 0x802BCCD4; return;
            }
            0x8029B63C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7408)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                cur_pc = 0x8029B648;
            }
            0x8029B648 => {
                cyc += 3;
                n.r[3] = n.r8(n.r[2] as u32) as i8 as i64 as u64;
                let b_taken = n.r[3] == n.r[30];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B744; return;
                } else {
                    cur_pc = 0x8029B654;
                }
            }
            0x8029B654 => {
                cyc += 2;
                let b_taken = (n.r[3] as i64) >= 0;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029B648; return; }
                    cur_pc = 0x8029B648;
                } else {
                    n.cycles = cyc; n.pc = 0x8029B65C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b65c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B65C => {
                cyc += 31;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7424)) as i32 as i64 as u64;
                n.r[3] = 0x1u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[6] = 0xFFFFFFFF803A0000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x73F0)) as i32 as i64 as u64;
                n.r[2] = n.r64(n.r[16] as u32);
                n.r[7] = 0xFFFFFFFF803A0000u64;
                n.r[6] = ((n.r[6] as i32) >> 2) as i64 as u64;
                n.dmult(n.r[2] as i64, n.r[6] as i64);
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x73F4)) as i32 as i64 as u64;
                n.r[3] = n.r64((n.r[16] as u32).wrapping_add(0x8));
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[7] = ((n.r[7] as i32) >> 2) as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x73F8)) as i32 as i64 as u64;
                n.r[4] = n.r64((n.r[16] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[16] as u32).wrapping_add(0x18));
                n.r[8] = ((n.r[8] as i32) >> 2) as i64 as u64;
                n.r[2] = n.lo;
                n.dmult(n.r[3] as i64, n.r[7] as i64);
                n.r[7] = n.r8((n.r[16] as u32).wrapping_add(0x55)) as u64;
                n.r[3] = n.lo;
                n.r[2] = n.r[2].wrapping_add(n.r[3]);
                n.r[3] = n.r16((n.r[16] as u32).wrapping_add(0x4C)) as u64;
                n.dmult(n.r[4] as i64, n.r[8] as i64);
                n.r[4] = n.lo;
                n.r[2] = n.r[2].wrapping_add(n.r[4]);
                let b_taken = (n.r[5] as i64) > 0;
                n.r[2] = n.r[2].wrapping_add(n.r[5]);
                if b_taken {
                    cur_pc = 0x8029B6E8;
                } else {
                    cur_pc = 0x8029B6D8;
                }
            }
            0x8029B6D8 => {
                cyc += 2;
                let b_taken = (n.r[2] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B710; return;
                } else {
                    cur_pc = 0x8029B6E0;
                }
            }
            0x8029B6E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029B6EC;
                } else {
                    cur_pc = 0x8029B6E8;
                }
            }
            0x8029B6E8 => {
                cyc += 2;
                let b_taken = (n.r[2] as i64) > 0;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B710; return;
                } else {
                    cur_pc = 0x8029B6F0;
                }
            }
            0x8029B6EC => {
                cyc += 2;
                n.r[1] = 0x1u64;
                cur_pc = 0x8029B6F0;
            }
            0x8029B6F0 => {
                cyc += 3;
                n.r[4] = ((n.r[3] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                let b_taken = n.r[7] == n.r[1];
                n.r[5] = ((n.r[3] as u32).wrapping_add(0xFFFFFC00)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B72C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029B6FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b6fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B6FC => {
                cyc += 3;
                n.r[7] = n.r8((n.r[16] as u32).wrapping_add(0x56)) as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x8029B72C;
                } else {
                    cur_pc = 0x8029B708;
                }
            }
            0x8029B708 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8029B744;
                } else {
                    cur_pc = 0x8029B710;
                }
            }
            0x8029B710 => {
                cyc += 4;
                n.r[1] = 0x1u64;
                n.r[4] = ((n.r[3] as u32).wrapping_add(0xFFFFFC00)) as i32 as i64 as u64;
                let b_taken = n.r[7] == n.r[1];
                n.r[5] = ((n.r[3] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8029B72C;
                } else {
                    cur_pc = 0x8029B720;
                }
            }
            0x8029B720 => {
                cyc += 3;
                n.r[7] = n.r8((n.r[16] as u32).wrapping_add(0x56)) as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x8029B744;
                } else {
                    cur_pc = 0x8029B72C;
                }
            }
            0x8029B72C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B734u64;
                n.cycles = cyc; n.pc = 0x8029B7CC; return;
            }
            0x8029B734 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x59)) as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                if b_taken {
                    cur_pc = 0x8029B744;
                } else {
                    cur_pc = 0x8029B740;
                }
            }
            0x8029B740 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x18C8), n.r[2] as u8);
                cur_pc = 0x8029B744;
            }
            0x8029B744 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7429)) as i32 as i64 as u64;
                n.r[3] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B7A4; return;
                } else {
                    cur_pc = 0x8029B758;
                }
            }
            0x8029B758 => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[3] = n.r16((n.r[3] as u32).wrapping_add(0x77FC)) as i16 as i64 as u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_add(0x7422)) as i16 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B774; return;
                } else {
                    cur_pc = 0x8029B770;
                }
            }
            0x8029B770 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029B774; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b774(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B774 => {
                cyc += 2;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8029B780;
                } else {
                    cur_pc = 0x8029B77C;
                }
            }
            0x8029B77C => {
                cyc += 2;
                n.r[4] = (0u32.wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8029B780;
            }
            0x8029B780 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B7A4;
                } else {
                    cur_pc = 0x8029B78C;
                }
            }
            0x8029B78C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x7427)) as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x8029B7A4;
                } else {
                    cur_pc = 0x8029B79C;
                }
            }
            0x8029B79C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B7A4u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.cycles = cyc; n.pc = 0x8029B994; return;
            }
            0x8029B7A4 => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029B7CC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = (n.r[4] as i64) >= 0;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                if b_taken {
                    cur_pc = 0x8029B7E0;
                } else {
                    cur_pc = 0x8029B7DC;
                }
            }
            0x8029B7DC => {
                cyc += 2;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x8029B7E0;
            }
            0x8029B7E0 => {
                cyc += 3;
                n.r[1] = if (n.r[4] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B7F0; return;
                } else {
                    cur_pc = 0x8029B7EC;
                }
            }
            0x8029B7EC => {
                cyc += 2;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029B7F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b7f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B7F0 => {
                cyc += 2;
                let b_taken = (n.r[5] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8029B7FC;
                } else {
                    cur_pc = 0x8029B7F8;
                }
            }
            0x8029B7F8 => {
                cyc += 2;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x8029B7FC;
            }
            0x8029B7FC => {
                cyc += 3;
                n.r[1] = if (n.r[5] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B80C;
                } else {
                    cur_pc = 0x8029B808;
                }
            }
            0x8029B808 => {
                cyc += 2;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x8029B80C;
            }
            0x8029B80C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029B814u64;
                n.cycles = cyc; n.pc = 0x8029B930; return;
            }
            0x8029B814 => {
                cyc += 8;
                n.r[8] = n.r[2];
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7410)) as i32 as i64 as u64;
                n.r[2] = n.r16(n.r[2] as u32) as u64;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7412)) as i32 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                n.r[3] = n.r16(n.r[3] as u32) as u64;
                if b_taken {
                    cur_pc = 0x8029B850;
                } else {
                    cur_pc = 0x8029B834;
                }
            }
            0x8029B834 => {
                cyc += 3;
                n.r[1] = 0xFFFu64;
                let b_taken = n.r[3] != n.r[1];
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x8029B850;
                } else {
                    cur_pc = 0x8029B840;
                }
            }
            0x8029B840 => {
                cyc += 4;
                n.w16((n.r[1] as u32).wrapping_add(0x7410), n.r[4] as u16);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7412), n.r[5] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B91C; return;
                } else {
                    cur_pc = 0x8029B850;
                }
            }
            0x8029B850 => {
                cyc += 6;
                n.r[3] = ((n.r[3] as u32) << 20) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 20) as i32 as i64 as u64;
                n.r[7] = ((n.r[5] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32) << 20) as i32 as i64 as u64;
                let b_taken = (n.r[7] as i64) > 0;
                n.r[4] = ((n.r[4] as u32) << 20) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B86C; return;
                } else {
                    cur_pc = 0x8029B868;
                }
            }
            0x8029B868 => {
                cyc += 2;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029B86C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b86c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B86C => {
                cyc += 3;
                n.r[7] = ((n.r[4] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[7] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8029B87C;
                } else {
                    cur_pc = 0x8029B878;
                }
            }
            0x8029B878 => {
                cyc += 2;
                n.r[2] = n.r[4];
                cur_pc = 0x8029B87C;
            }
            0x8029B87C => {
                cyc += 9;
                n.r[2] = ((n.r[2] as u32) >> 20) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32) >> 20) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7410)) as i32 as i64 as u64;
                n.w16(n.r[4] as u32, n.r[2] as u16);
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7412)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8029B8A0u64;
                n.w16(n.r[4] as u32, n.r[3] as u16);
                n.cycles = cyc; n.pc = 0x8029B930; return;
            }
            0x8029B8A0 => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B91C; return;
                } else {
                    cur_pc = 0x8029B8AC;
                }
            }
            0x8029B8AC => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B91C; return;
                } else {
                    cur_pc = 0x8029B8BC;
                }
            }
            0x8029B8BC => {
                cyc += 7;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x742F), n.r[8] as u8);
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x742C)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B91C; return;
                } else {
                    cur_pc = 0x8029B8D8;
                }
            }
            0x8029B8D8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x742E)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B91C; return;
                } else {
                    cur_pc = 0x8029B8E8;
                }
            }
            0x8029B8E8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x742D)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x8029B904;
                } else {
                    cur_pc = 0x8029B8FC;
                }
            }
            0x8029B8FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029B908; return;
                } else {
                    cur_pc = 0x8029B904;
                }
            }
            0x8029B904 => {
                cyc += 2;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029B908; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029b908(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B908 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x742D), n.r[8] as u8);
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x742E), n.r[8] as u8);
                cur_pc = 0x8029B91C;
            }
            0x8029B91C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029B930 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[3] = n.r16((n.r[3] as u32).wrapping_add(0x7410)) as u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_add(0x7412)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.r[1] = if (n.r[2] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8029B96C;
                } else {
                    cur_pc = 0x8029B95C;
                }
            }
            0x8029B95C => {
                cyc += 4;
                n.r[4] = 0xFFFu64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8029B980;
                } else {
                    cur_pc = 0x8029B96C;
                }
            }
            0x8029B96C => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8029B980;
                } else {
                    cur_pc = 0x8029B97C;
                }
            }
            0x8029B97C => {
                cyc += 2;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                cur_pc = 0x8029B980;
            }
            0x8029B980 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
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

pub fn f_8029b994(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029B994 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x7428)) as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[9]);
                n.r[9] = 0x1B58u64;
                n.multu(n.r[8] as u32, n.r[9] as u32);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[13]);
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[12] = 0xFFFFFFFF803A0000u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x73FC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7400)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7404)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[21]);
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[20]);
                n.r[9] = n.lo;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2984)) as i32 as i64 as u64;
                n.r[21] = 0x1u64;
                n.r[11] = ((n.r[11] as u32) << 13) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029BA14; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ba14(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BA14 => {
                cyc += 33;
                n.r[12] = ((n.r[12] as u32) << 13) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 13) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.r[13] = n.r[13];
                n.r[12] = n.r[12];
                n.r[11] = n.r[11];
                n.r[21] = n.r[21];
                n.r[8] = n.r[8];
                n.r[9] = n.r[9];
                n.r[20] = 0u64;
                n.r[19] = 0u64;
                n.r[18] = 0u64;
                n.r[17] = 0u64;
                n.r[16] = 0u64;
                n.r[15] = 0u64;
                n.r[14] = 0u64;
                n.r[10] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8029BA98u64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029ba98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BA98 => {
                cyc += 33;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC3C), n.r[2] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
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
                cur_pc = 0x8029BB18;
            }
            0x8029BB18 => {
                cyc += 4;
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029bb28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BB28 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD310)) as i32 as i64 as u64;
                cur_pc = 0x8029BB48;
            }
            0x8029BB48 => {
                cyc += 3;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0xF8)) as u64;
                n.r[4] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x8029BB50;
            }
            0x8029BB50 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x8029BB74;
                } else {
                    cur_pc = 0x8029BB58;
                }
            }
            0x8029BB58 => {
                cyc += 5;
                n.r[5] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[5] == n.r[16];
                if b_taken {
                    cur_pc = 0x8029BB7C;
                } else {
                    cur_pc = 0x8029BB6C;
                }
            }
            0x8029BB6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029BB50; return; }
                    cur_pc = 0x8029BB50;
                } else {
                    cur_pc = 0x8029BB74;
                }
            }
            0x8029BB74 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029BB48; return; }
                    cur_pc = 0x8029BB48;
                } else {
                    cur_pc = 0x8029BB7C;
                }
            }
            0x8029BB7C => {
                cyc += 3;
                n.r[3] = n.r8(n.r[2] as u32) as u64;
                n.r[4] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x8029BB84;
            }
            0x8029BB84 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BBA8; return;
                } else {
                    cur_pc = 0x8029BB8C;
                }
            }
            0x8029BB8C => {
                cyc += 5;
                n.r[6] = n.r8(n.r[4] as u32) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[24] == n.r[6];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BCE4; return;
                } else {
                    cur_pc = 0x8029BBA0;
                }
            }
            0x8029BBA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029BB84; return; }
                    cur_pc = 0x8029BB84;
                } else {
                    n.cycles = cyc; n.pc = 0x8029BBA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029bba8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BBA8 => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF802F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x9u64;
                n.r[5] = 0x0u64;
                let b_taken = n.r[3] == n.r[1];
                n.r[1] = if (n.r[24] as i64) < (19i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8029BBC8;
                } else {
                    cur_pc = 0x8029BBC0;
                }
            }
            0x8029BBC0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BCF0; return;
                } else {
                    cur_pc = 0x8029BBC8;
                }
            }
            0x8029BBC8 => {
                cyc += 3;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0xF9)) as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BCF0; return;
                } else {
                    cur_pc = 0x8029BBD4;
                }
            }
            0x8029BBD4 => {
                cyc += 28;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x73F0)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[3] = n.r64(n.r[16] as u32);
                n.r[6] = n.r64((n.r[16] as u32).wrapping_add(0x8));
                n.r[4] = ((n.r[4] as i32) >> 2) as i64 as u64;
                n.dmult(n.r[4] as i64, n.r[3] as i64);
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x73F4)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 2) as i64 as u64;
                n.r[3] = n.lo;
                n.dmult(n.r[4] as i64, n.r[6] as i64);
                n.r[6] = n.r64((n.r[16] as u32).wrapping_add(0x10));
                n.r[4] = n.lo;
                n.r[3] = n.r[3].wrapping_add(n.r[4]);
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x73F8)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 2) as i64 as u64;
                n.dmult(n.r[4] as i64, n.r[6] as i64);
                n.r[6] = n.r64((n.r[16] as u32).wrapping_add(0x18));
                n.r[4] = n.lo;
                n.r[3] = n.r[3].wrapping_add(n.r[4]);
                let b_taken = (n.r[6] as i64) > 0;
                n.r[3] = n.r[3].wrapping_add(n.r[6]);
                if b_taken {
                    cur_pc = 0x8029BC54;
                } else {
                    cur_pc = 0x8029BC44;
                }
            }
            0x8029BC44 => {
                cyc += 2;
                let b_taken = (n.r[3] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BC64; return;
                } else {
                    cur_pc = 0x8029BC4C;
                }
            }
            0x8029BC4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BC5C; return;
                } else {
                    cur_pc = 0x8029BC54;
                }
            }
            0x8029BC54 => {
                cyc += 2;
                let b_taken = (n.r[3] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BC64; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029BC5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029bc5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BC5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8029BC68;
                } else {
                    cur_pc = 0x8029BC64;
                }
            }
            0x8029BC64 => {
                cyc += 2;
                n.r[3] = 0x1u64;
                cur_pc = 0x8029BC68;
            }
            0x8029BC68 => {
                cyc += 3;
                n.r[4] = n.r8((n.r[16] as u32).wrapping_add(0x54)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BCDC; return;
                } else {
                    cur_pc = 0x8029BC74;
                }
            }
            0x8029BC74 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BCF0; return;
                } else {
                    cur_pc = 0x8029BC7C;
                }
            }
            0x8029BC7C => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFD825)) as i32 as i64 as u64;
                n.r[6] = n.r8(n.r[4] as u32) as u64;
                n.r[6] = n.r[6] ^ 0x1u64;
                n.w8(n.r[4] as u32, n.r[6] as u8);
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0xF8)) as u64;
                n.r[6] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x8029BC98;
            }
            0x8029BC98 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BCF0; return;
                } else {
                    cur_pc = 0x8029BCA0;
                }
            }
            0x8029BCA0 => {
                cyc += 6;
                n.r[3] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[3] as u32).wrapping_add(0x54)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029BC98; return; }
                    cur_pc = 0x8029BC98;
                } else {
                    cur_pc = 0x8029BCB8;
                }
            }
            0x8029BCB8 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029BCD0;
                } else {
                    cur_pc = 0x8029BCC4;
                }
            }
            0x8029BCC4 => {
                cyc += 3;
                n.r[2] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[3] as u32).wrapping_add(0x54), n.r[2] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029BC98; return; }
                    cur_pc = 0x8029BC98;
                } else {
                    cur_pc = 0x8029BCD0;
                }
            }
            0x8029BCD0 => {
                cyc += 3;
                n.r[2] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[3] as u32).wrapping_add(0x54), n.r[2] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8029BC98; return; }
                    cur_pc = 0x8029BC98;
                } else {
                    n.cycles = cyc; n.pc = 0x8029BCDC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029bcdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BCDC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[16] as u32).wrapping_add(0x54), n.r[3] as u8);
                if b_taken {
                    cur_pc = 0x8029BCF0;
                } else {
                    cur_pc = 0x8029BCE4;
                }
            }
            0x8029BCE4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8029BCECu64;
                n.cycles = cyc; n.pc = 0x8029B614; return;
            }
            0x8029BCEC => {
                cyc += 2;
                n.r[5] = 0x1u64;
                cur_pc = 0x8029BCF0;
            }
            0x8029BCF0 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029BD0C => {
                cyc += 3;
                n.r[18] = 0x4u64;
                n.r[15] = 0x0u64;
                cur_pc = 0x8029BD14;
            }
            0x8029BD14 => {
                cyc += 3;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BEDC; return;
                } else {
                    cur_pc = 0x8029BD20;
                }
            }
            0x8029BD20 => {
                cyc += 2;
                let b_taken = n.r[18] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BD68; return;
                } else {
                    cur_pc = 0x8029BD28;
                }
            }
            0x8029BD28 => {
                cyc += 2;
                let b_taken = n.r[18] == n.r[1];
                if b_taken {
                    cur_pc = 0x8029BD4C;
                } else {
                    cur_pc = 0x8029BD30;
                }
            }
            0x8029BD30 => {
                cyc += 7;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r32((n.r[16] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BD80; return;
                } else {
                    cur_pc = 0x8029BD4C;
                }
            }
            0x8029BD4C => {
                cyc += 7;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[16] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r32((n.r[16] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BD80; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029BD68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029bd68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BD68 => {
                cyc += 7;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[16] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[16] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                cur_pc = 0x8029BD80;
            }
            0x8029BD80 => {
                cyc += 27;
                n.r[5] = ((n.r[2] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[8] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[2] as i64, n.r[2] as i64);
                n.r[6] = ((n.r[3] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[9] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[4] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[10] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.dmult(n.r[3] as i64, n.r[3] as i64);
                n.r[9] = n.lo;
                n.r[8] = n.r[8].wrapping_add(n.r[9]);
                n.dmult(n.r[4] as i64, n.r[4] as i64);
                n.r[9] = n.lo;
                n.r[8] = n.r[8].wrapping_add(n.r[9]);
                n.dmult(n.r[2] as i64, n.r[5] as i64);
                n.r[9] = n.lo;
                n.dmult(n.r[3] as i64, n.r[6] as i64);
                n.r[10] = n.lo;
                n.r[9] = n.r[9].wrapping_add(n.r[10]);
                cur_pc = 0x8029BDE8;
            }
            0x8029BDE8 => {
                cyc += 7;
                n.dmult(n.r[4] as i64, n.r[7] as i64);
                n.r[10] = n.lo;
                n.r[9] = n.r[9].wrapping_add(n.r[10]);
                n.r[9] = n.r[9] << 1;
                n.dmult(n.r[5] as i64, n.r[5] as i64);
                n.r[10] = n.lo;
                n.cycles = cyc; n.pc = 0x8029BE00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029be00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BE00 => {
                cyc += 24;
                n.dmult(n.r[6] as i64, n.r[6] as i64);
                n.r[19] = n.lo;
                n.r[10] = n.r[10].wrapping_add(n.r[19]);
                n.dmult(n.r[7] as i64, n.r[7] as i64);
                n.r[19] = n.lo;
                n.r[10] = n.r[10].wrapping_add(n.r[19]);
                n.dmult(n.r[14] as i64, n.r[14] as i64);
                n.r[19] = n.lo;
                n.r[10] = n.r[10].wrapping_sub(n.r[19]);
                n.dmultu(n.r[9], n.r[9]);
                n.r[19] = n.lo;
                n.dmultu(n.r[8], n.r[10]);
                n.r[20] = n.lo;
                n.r[20] = n.r[20] << 2;
                n.r[19] = n.r[19].wrapping_sub(n.r[20]);
                let b_taken = (n.r[19] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BD14; return;
                } else {
                    cur_pc = 0x8029BE60;
                }
            }
            0x8029BE60 => {
                cyc += 17;
                n.fpu_dmtc1(2, n.r[19]);
                n.r[9] = 0u64.wrapping_sub(n.r[9]);
                n.fpu_dmtc1(4, n.r[9]);
                n.fpu_l(32, 2, 2);
                n.r[8] = n.r[8] << 1;
                n.fpu_dmtc1(0, n.r[8]);
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_l(32, 4, 4);
                n.fpu_s(4, 2, 2, 0);
                n.fpu_l(32, 0, 0);
                n.fpu_s(0, 6, 4, 2);
                n.fpu_s(3, 6, 6, 0);
                n.fpu_s(60, 0, 6, 8);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BEB8; return;
                } else {
                    cur_pc = 0x8029BEA4;
                }
            }
            0x8029BEA4 => {
                cyc += 3;
                n.fpu_s(63, 0, 6, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BEB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029BEB0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029beb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BEB0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8029BEDC;
                } else {
                    cur_pc = 0x8029BEB8;
                }
            }
            0x8029BEB8 => {
                cyc += 5;
                n.fpu_s(1, 6, 4, 2);
                n.fpu_s(3, 6, 6, 0);
                n.fpu_s(60, 0, 6, 8);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BD14; return;
                } else {
                    cur_pc = 0x8029BECC;
                }
            }
            0x8029BECC => {
                cyc += 3;
                n.fpu_s(63, 0, 6, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BD14; return;
                } else {
                    cur_pc = 0x8029BED8;
                }
            }
            0x8029BED8 => {
                cyc += 2;
                n.r[15] = 0x1u64;
                cur_pc = 0x8029BEDC;
            }
            0x8029BEDC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029BEE4 => {
                cyc += 27;
                n.r[2] = n.r32((n.r[16] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[16] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = ((n.r[2] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[5] as i64, n.r[5] as i64);
                n.r[6] = ((n.r[3] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[4] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.lo;
                n.dmult(n.r[6] as i64, n.r[6] as i64);
                n.r[9] = n.lo;
                n.r[8] = n.r[8].wrapping_add(n.r[9]);
                n.dmult(n.r[7] as i64, n.r[7] as i64);
                n.r[10] = n.lo;
                n.r[8] = n.r[8].wrapping_add(n.r[10]);
                n.fpu_dmtc1(0, n.r[8]);
                n.fpu_l(32, 0, 0);
                n.fpu_s(4, 0, 0, 0);
                n.fpu_s(37, 0, 0, 0);
                n.r[8] = n.fpu_dmfc1(0);
                n.r[1] = if (n.r[14] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BF58; return;
                } else {
                    cur_pc = 0x8029BF50;
                }
            }
            0x8029BF50 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029BF5C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029BF58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029bf58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BF58 => {
                cyc += 2;
                n.r[15] = 0x1u64;
                cur_pc = 0x8029BF5C;
            }
            0x8029BF5C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8029BF64 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[11]);
                n.r[10] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[3] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(14, n.r[10] as u32);
                n.fpu_mtc1(16, n.r[11] as u32);
                n.r[1] = 0x40000000u64;
                n.fpu_w(32, 14, 14);
                n.fpu_mtc1(22, n.r[1] as u32);
                n.fpu_mtc1(10, n.r[8] as u32);
                n.fpu_mtc1(12, n.r[9] as u32);
                n.fpu_mtc1(0, 0u32);
                n.fpu_w(32, 16, 16);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[14]);
                n.fpu_s(3, 18, 14, 22);
                n.fpu_mtc1(14, n.r[6] as u32);
                n.r[10] = 0x4u64;
                n.r[15] = 0x1u64;
                n.fpu_w(32, 14, 14);
                n.fpu_w(32, 10, 10);
                n.fpu_s(3, 20, 16, 22);
                n.fpu_mtc1(16, n.r[7] as u32);
                n.fpu_w(32, 16, 16);
                n.fpu_s(0, 18, 14, 18);
                n.fpu_s(3, 18, 18, 22);
                n.fpu_s(0, 20, 16, 20);
                n.fpu_w(32, 12, 12);
                n.fpu_s(3, 20, 20, 22);
                cur_pc = 0x8029BFE4;
            }
            0x8029BFE4 => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C0C0; return;
                } else {
                    cur_pc = 0x8029BFF0;
                }
            }
            0x8029BFF0 => {
                cyc += 2;
                let b_taken = n.r[10] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C038; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029BFF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8029bff8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8029BFF8 => {
                cyc += 2;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8029C01C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8029C000; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

