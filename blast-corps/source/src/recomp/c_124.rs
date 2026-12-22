// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802DF000 {
            if v_pc < 0x802DE810 {
                if v_pc < 0x802DE3F0 {
                    if v_pc < 0x802DE1F8 {
                        if v_pc >= 0x802DE000 && v_pc <= 0x802DE0A4 { f_802de000(n); }
                        else                         if v_pc >= 0x802DE0AC && v_pc <= 0x802DE14C { f_802de0ac(n); }
                        else                         if v_pc >= 0x802DE150 && v_pc <= 0x802DE1F4 { f_802de150(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DE1F8 && v_pc <= 0x802DE264 { f_802de1f8(n); }
                        else                         if v_pc >= 0x802DE26C && v_pc <= 0x802DE2CC { f_802de26c(n); }
                        else                         if v_pc >= 0x802DE2D8 && v_pc <= 0x802DE34C { f_802de2d8(n); }
                        else                         if v_pc >= 0x802DE374 && v_pc <= 0x802DE3DC { f_802de374(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DE570 {
                        if v_pc >= 0x802DE3F0 && v_pc <= 0x802DE484 { f_802de3f0(n); }
                        else                         if v_pc >= 0x802DE48C && v_pc <= 0x802DE4F4 { f_802de48c(n); }
                        else                         if v_pc >= 0x802DE500 && v_pc <= 0x802DE568 { f_802de500(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DE570 && v_pc <= 0x802DE614 { f_802de570(n); }
                        else                         if v_pc >= 0x802DE61C && v_pc <= 0x802DE698 { f_802de61c(n); }
                        else                         if v_pc >= 0x802DE6B0 && v_pc <= 0x802DE758 { f_802de6b0(n); }
                        else                         if v_pc >= 0x802DE75C && v_pc <= 0x802DE808 { f_802de75c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802DEBDC {
                    if v_pc < 0x802DE9FC {
                        if v_pc >= 0x802DE810 && v_pc <= 0x802DE8A4 { f_802de810(n); }
                        else                         if v_pc >= 0x802DE8AC && v_pc <= 0x802DE944 { f_802de8ac(n); }
                        else                         if v_pc >= 0x802DE948 && v_pc <= 0x802DE9BC { f_802de948(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DE9FC && v_pc <= 0x802DEA6C { f_802de9fc(n); }
                        else                         if v_pc >= 0x802DEA74 && v_pc <= 0x802DEAE8 { f_802dea74(n); }
                        else                         if v_pc >= 0x802DEAF0 && v_pc <= 0x802DEB54 { f_802deaf0(n); }
                        else                         if v_pc >= 0x802DEB5C && v_pc <= 0x802DEBD4 { f_802deb5c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DEDCC {
                        if v_pc >= 0x802DEBDC && v_pc <= 0x802DEC48 { f_802debdc(n); }
                        else                         if v_pc >= 0x802DEC64 && v_pc <= 0x802DECC4 { f_802dec64(n); }
                        else                         if v_pc >= 0x802DECE0 && v_pc <= 0x802DED44 { f_802dece0(n); }
                        else                         if v_pc >= 0x802DED48 && v_pc <= 0x802DEDA8 { f_802ded48(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DEDCC && v_pc <= 0x802DEE44 { f_802dedcc(n); }
                        else                         if v_pc >= 0x802DEE68 && v_pc <= 0x802DEEFC { f_802dee68(n); }
                        else                         if v_pc >= 0x802DEF04 && v_pc <= 0x802DEF6C { f_802def04(n); }
                        else                         if v_pc >= 0x802DEF74 && v_pc <= 0x802DEFF8 { f_802def74(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802DF740 {
                if v_pc < 0x802DF3BC {
                    if v_pc < 0x802DF198 {
                        if v_pc >= 0x802DF000 && v_pc <= 0x802DF06C { f_802df000(n); }
                        else                         if v_pc >= 0x802DF084 && v_pc <= 0x802DF110 { f_802df084(n); }
                        else                         if v_pc >= 0x802DF11C && v_pc <= 0x802DF17C { f_802df11c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DF198 && v_pc <= 0x802DF238 { f_802df198(n); }
                        else                         if v_pc >= 0x802DF24C && v_pc <= 0x802DF2AC { f_802df24c(n); }
                        else                         if v_pc >= 0x802DF2B4 && v_pc <= 0x802DF324 { f_802df2b4(n); }
                        else                         if v_pc >= 0x802DF330 && v_pc <= 0x802DF3B0 { f_802df330(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DF568 {
                        if v_pc >= 0x802DF3BC && v_pc <= 0x802DF44C { f_802df3bc(n); }
                        else                         if v_pc >= 0x802DF45C && v_pc <= 0x802DF4F0 { f_802df45c(n); }
                        else                         if v_pc >= 0x802DF500 && v_pc <= 0x802DF558 { f_802df500(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DF568 && v_pc <= 0x802DF5E0 { f_802df568(n); }
                        else                         if v_pc >= 0x802DF5F4 && v_pc <= 0x802DF60C { f_802df5f4(n); }
                        else                         if v_pc >= 0x802DF624 && v_pc <= 0x802DF624 { f_802df624(n); }
                        else                         if v_pc >= 0x802DF6A4 && v_pc <= 0x802DF720 { f_802df6a4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802DFB4C {
                    if v_pc < 0x802DF944 {
                        if v_pc >= 0x802DF740 && v_pc <= 0x802DF7EC { f_802df740(n); }
                        else                         if v_pc >= 0x802DF7F8 && v_pc <= 0x802DF888 { f_802df7f8(n); }
                        else                         if v_pc >= 0x802DF8A0 && v_pc <= 0x802DF934 { f_802df8a0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DF944 && v_pc <= 0x802DF9B4 { f_802df944(n); }
                        else                         if v_pc >= 0x802DF9E4 && v_pc <= 0x802DFA78 { f_802df9e4(n); }
                        else                         if v_pc >= 0x802DFA7C && v_pc <= 0x802DFAC8 { f_802dfa7c(n); }
                        else                         if v_pc >= 0x802DFACC && v_pc <= 0x802DFB48 { f_802dfacc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802DFDA4 {
                        if v_pc >= 0x802DFB4C && v_pc <= 0x802DFBCC { f_802dfb4c(n); }
                        else                         if v_pc >= 0x802DFBE4 && v_pc <= 0x802DFC54 { f_802dfbe4(n); }
                        else                         if v_pc >= 0x802DFC74 && v_pc <= 0x802DFCF4 { f_802dfc74(n); }
                        else                         if v_pc >= 0x802DFD1C && v_pc <= 0x802DFD60 { f_802dfd1c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802DFDA4 && v_pc <= 0x802DFE24 { f_802dfda4(n); }
                        else                         if v_pc >= 0x802DFE4C && v_pc <= 0x802DFE90 { f_802dfe4c(n); }
                        else                         if v_pc >= 0x802DFEF0 && v_pc <= 0x802DFF88 { f_802dfef0(n); }
                        else                         if v_pc >= 0x802DFF90 && v_pc <= 0x802DFFEC { f_802dff90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802DE000 || nxt > 0x802DFFEC { return; }
    }
}

pub fn f_802de000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE000 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[2] = 0x3E8u64;
                n.r[3] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802DE01C;
                } else {
                    cur_pc = 0x802DE014;
                }
            }
            0x802DE014 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[3];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE01C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE024 => {
                cyc += 33;
                n.r[14] = n.r8((n.r[4] as u32).wrapping_add(0x36)) as u64;
                n.r[15] = n.r8((n.r[4] as u32).wrapping_add(0x33)) as u64;
                n.r[25] = n.r8((n.r[4] as u32).wrapping_add(0x30)) as u64;
                n.r[10] = n.r8((n.r[4] as u32).wrapping_add(0x31)) as u64;
                n.multu(n.r[14] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[5] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x9)) as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0xD)) as u64;
                n.r[24] = n.lo;
                n.multu(n.r[24] as u32, n.r[25] as u32);
                n.r[25] = n.r16((n.r[5] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[3] = n.lo;
                n.r[8] = ((n.r[3] as i32) >> 6) as i64 as u64;
                n.r[3] = n.r[8];
                n.multu(n.r[13] as u32, n.r[15] as u32);
                n.r[24] = n.lo;
                n.multu(n.r[24] as u32, n.r[25] as u32);
                n.r[6] = n.lo;
                n.r[8] = ((n.r[6] as i32) >> 14) as i64 as u64;
                n.multu(n.r[3] as u32, n.r[8] as u32);
                n.r[3] = n.lo;
                n.r[10] = ((n.r[3] as u32) >> 15) as i32 as i64 as u64;
                n.r[2] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[2] as i32) >> 16) as i64 as u64;
                cur_pc = 0x802DE0A4;
            }
            0x802DE0A4 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[9];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de0ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE0AC => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[6] as u32);
                n.r[22] = n.r32((n.r[5] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[20] = n.r[4];
                n.r[21] = n.r[5];
                n.r[14] = n.r8((n.r[22] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.r[10] = 0x3u64;
                    n.cycles = cyc; n.pc = 0x802DE150; return;
                } else {
                    cur_pc = 0x802DE0EC;
                }
            }
            0x802DE0EC => {
                cyc += 4;
                n.r[16] = n.r32((n.r[4] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[19] = 0x6u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[10] = 0x3u64;
                    n.cycles = cyc; n.pc = 0x802DE150; return;
                } else {
                    cur_pc = 0x802DE0FC;
                }
            }
            0x802DE0FC => {
                cyc += 4;
                n.r[15] = n.r16((n.r[16] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[17] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                let b_taken = n.r[19] != n.r[15];
                if b_taken {
                    cur_pc = 0x802DE144;
                } else {
                    cur_pc = 0x802DE10C;
                }
            }
            0x802DE10C => {
                cyc += 3;
                n.r[24] = n.r32((n.r[16] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[21] != n.r[24];
                if b_taken {
                    cur_pc = 0x802DE144;
                } else {
                    cur_pc = 0x802DE118;
                }
            }
            0x802DE118 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                n.r[18] = ((n.r[20] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DE130;
                } else {
                    cur_pc = 0x802DE120;
                }
            }
            0x802DE120 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[17] as u32).wrapping_add(0x8), n.r[9] as u32);
                cur_pc = 0x802DE130;
            }
            0x802DE130 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DE138u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802DE138 => {
                cyc += 3;
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802DE144u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802DE144 => {
                cyc += 2;
                let b_taken = n.r[17] != 0u64;
                n.r[16] = n.r[17];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DE0FC; return; }
                    cur_pc = 0x802DE0FC;
                } else {
                    cur_pc = 0x802DE14C;
                }
            }
            0x802DE14C => {
                cyc += 2;
                n.r[10] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802DE150; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de150(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE150 => {
                cyc += 12;
                n.w8((n.r[22] as u32).wrapping_add(0x33), 0u64 as u8);
                n.w8((n.r[22] as u32).wrapping_add(0x34), n.r[10] as u8);
                n.w8((n.r[22] as u32).wrapping_add(0x30), 0u64 as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[20] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = n.r[21];
                n.r[6] = 0u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[22] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[4] = n.r32((n.r[20] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DE180u64;
                n.r[18] = ((n.r[20] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E45B0; return;
            }
            0x802DE180 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[20] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = n.r[21];
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF802DE194u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802DE194 => {
                cyc += 7;
                n.r[14] = 0x5u64;
                n.w16((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[21] as u32);
                n.r[4] = n.r[18];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DE1B0u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802DE1B0 => {
                cyc += 10;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE1D8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r[4];
                n.r[8] = 0u64;
                let b_taken = n.r[7] == 0u64;
                n.r[9] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE26C; return;
                } else {
                    cur_pc = 0x802DE1F4;
                }
            }
            0x802DE1F4 => {
                cyc += 2;
                n.r[4] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802DE1F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de1f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE1F8 => {
                cyc += 5;
                n.r[14] = n.r16((n.r[7] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[3] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[14];
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DE264;
                } else {
                    cur_pc = 0x802DE20C;
                }
            }
            0x802DE20C => {
                cyc += 3;
                n.r[15] = n.r32((n.r[7] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[5] != n.r[15];
                n.r[1] = if (n.r[6] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802DE264;
                } else {
                    cur_pc = 0x802DE218;
                }
            }
            0x802DE218 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[4] = n.r[7];
                if b_taken {
                    cur_pc = 0x802DE25C;
                } else {
                    cur_pc = 0x802DE220;
                }
            }
            0x802DE220 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                    cur_pc = 0x802DE238;
                } else {
                    cur_pc = 0x802DE228;
                }
            }
            0x802DE228 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                cur_pc = 0x802DE238;
            }
            0x802DE238 => {
                cyc += 3;
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[9] as u8);
                n.r[31] = 0xFFFFFFFF802DE244u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802DE244 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DE254u64;
                n.r[5] = ((n.r[10] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802DE254 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE26C; return;
                } else {
                    cur_pc = 0x802DE25C;
                }
            }
            0x802DE25C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE26C; return;
                } else {
                    cur_pc = 0x802DE264;
                }
            }
            0x802DE264 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                n.r[7] = n.r[2];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DE1F8; return; }
                    cur_pc = 0x802DE1F8;
                } else {
                    n.cycles = cyc; n.pc = 0x802DE26C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de26c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE26C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[2] = n.r[9];
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE280 => {
                cyc += 5;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.r[6] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE2E8; return;
                } else {
                    cur_pc = 0x802DE294;
                }
            }
            0x802DE294 => {
                cyc += 2;
                let b_taken = n.r[3] != n.r[6];
                if b_taken {
                    n.r[2] = n.r[3];
                    n.cycles = cyc; n.pc = 0x802DE2DC; return;
                } else {
                    cur_pc = 0x802DE29C;
                }
            }
            0x802DE29C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[15] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802DE2B4;
                } else {
                    cur_pc = 0x802DE2A4;
                }
            }
            0x802DE2A4 => {
                cyc += 3;
                n.r[14] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[2] as u32, n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802DE2B8;
                } else {
                    cur_pc = 0x802DE2B0;
                }
            }
            0x802DE2B0 => {
                cyc += 2;
                n.r[15] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                cur_pc = 0x802DE2B4;
            }
            0x802DE2B4 => {
                cyc += 2;
                n.w32((n.r[4] as u32).wrapping_add(0x64), n.r[15] as u32);
                cur_pc = 0x802DE2B8;
            }
            0x802DE2B8 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let b_taken = n.r[3] != n.r[24];
                if b_taken {
                    n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                    cur_pc = 0x802DE2CC;
                } else {
                    cur_pc = 0x802DE2C4;
                }
            }
            0x802DE2C4 => {
                cyc += 3;
                n.w32((n.r[4] as u32).wrapping_add(0x68), n.r[2] as u32);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                cur_pc = 0x802DE2CC;
            }
            0x802DE2CC => {
                cyc += 3;
                n.w32(n.r[3] as u32, n.r[25] as u32);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[4] as u32).wrapping_add(0x6C), n.r[3] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de2d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE2D8 => {
                cyc += 2;
                n.r[2] = n.r[3];
                cur_pc = 0x802DE2DC;
            }
            0x802DE2DC => {
                cyc += 3;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE294; return;
                } else {
                    cur_pc = 0x802DE2E8;
                }
            }
            0x802DE2E8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE2F0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[7] = n.r[4];
                let b_taken = n.r[14] != n.r[1];
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE3BC; return;
                } else {
                    cur_pc = 0x802DE30C;
                }
            }
            0x802DE30C => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                n.r[4] = n.r[6];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE3BC; return;
                } else {
                    cur_pc = 0x802DE314;
                }
            }
            0x802DE314 => {
                cyc += 4;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF802DE324u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[7] as u32);
                n.cycles = cyc; n.pc = 0x802E4400; return;
            }
            0x802DE324 => {
                cyc += 3;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE3BC; return;
                } else {
                    cur_pc = 0x802DE330;
                }
            }
            0x802DE330 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[7] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[4] = n.r[6];
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.w16((n.r[29] as u32).wrapping_add(0x28), 0u64 as u16);
                    n.cycles = cyc; n.pc = 0x802DE39C; return;
                } else {
                    cur_pc = 0x802DE340;
                }
            }
            0x802DE340 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF802DE34Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[7] as u32);
                n.cycles = cyc; n.pc = 0x802E3FC8; return;
            }
            0x802DE34C => {
                cyc += 10;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[7] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[25] = ((n.r[2] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r[6];
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.w16((n.r[29] as u32).wrapping_add(0x28), 0u64 as u16);
                    n.cycles = cyc; n.pc = 0x802DE39C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DE374; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de374(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE374 => {
                cyc += 3;
                n.r[5] = n.r32((n.r[7] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DE380u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[7] as u32);
                n.cycles = cyc; n.pc = 0x802E3FAC; return;
            }
            0x802DE380 => {
                cyc += 5;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[2] = n.r32((n.r[7] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[10] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DE398;
                } else {
                    cur_pc = 0x802DE394;
                }
            }
            0x802DE394 => {
                cyc += 2;
                n.w32((n.r[7] as u32).wrapping_add(0x84), n.r[10] as u32);
                cur_pc = 0x802DE398;
            }
            0x802DE398 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x28), 0u64 as u16);
                cur_pc = 0x802DE39C;
            }
            0x802DE39C => {
                cyc += 8;
                n.r[11] = n.r32((n.r[7] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = ((n.r[7] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.multu(n.r[11] as u32, n.r[12] as u32);
                n.r[6] = n.lo;
                n.r[31] = 0xFFFFFFFF802DE3BCu64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802DE3BC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE3CC => {
                cyc += 4;
                n.r[14] = n.r8((n.r[4] as u32).wrapping_add(0x8)) as u64;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE43C; return;
                } else {
                    cur_pc = 0x802DE3DC;
                }
            }
            0x802DE3DC => {
                cyc += 5;
                n.r[15] = n.r8((n.r[4] as u32).wrapping_add(0x9)) as u64;
                n.r[1] = 0x51u64;
                n.r[2] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE43C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DE3F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de3f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE3F0 => {
                cyc += 12;
                n.r[14] = n.r8((n.r[2] as u32).wrapping_add(0x8)) as u64;
                n.r[24] = n.r8((n.r[2] as u32).wrapping_add(0x7)) as u64;
                n.r[6] = n.r32((n.r[5] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[2] as u32).wrapping_add(0x9)) as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r[25] | n.r[15];
                n.r[3] = n.r[24] | n.r[14];
                n.fpu_mtc1(4, n.r[3] as u32);
                n.r[24] = 0x1E8u64;
                let b_taken = n.r[6] == 0u64;
                n.fpu_w(32, 0, 4);
                if b_taken {
                    cur_pc = 0x802DE438;
                } else {
                    cur_pc = 0x802DE420;
                }
            }
            0x802DE420 => {
                cyc += 6;
                n.fpu_lwc1(6, (n.r[6] as u32).wrapping_add(0x14));
                n.fpu_s(2, 8, 0, 6);
                n.fpu_s(13, 10, 8, 0);
                n.r[15] = n.fpu_mfc1(10);
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[5] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE438 => {
                cyc += 2;
                n.w32((n.r[5] as u32).wrapping_add(0x24), n.r[24] as u32);
                cur_pc = 0x802DE43C;
            }
            0x802DE43C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE444 => {
                cyc += 11;
                n.r[15] = n.r8((n.r[4] as u32).wrapping_add(0x31)) as u64;
                n.r[14] = n.r32((n.r[5] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x7)) as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0xC)) as u64;
                n.r[3] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) > 0;
                if b_taken {
                    n.r[1] = if (n.r[3] as i64) < (127i64) { 1 } else { 0 };
                    cur_pc = 0x802DE478;
                } else {
                    cur_pc = 0x802DE470;
                }
            }
            0x802DE470 => {
                cyc += 3;
                n.r[3] = 0u64;
                n.r[1] = if (n.r[3] as i64) < (127i64) { 1 } else { 0 };
                cur_pc = 0x802DE478;
            }
            0x802DE478 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802DE484;
                } else {
                    cur_pc = 0x802DE480;
                }
            }
            0x802DE480 => {
                cyc += 2;
                n.r[3] = 0x7Fu64;
                cur_pc = 0x802DE484;
            }
            0x802DE484 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[3] & 0xFFu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de48c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE48C => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = n.r[6] & 0xFFu64;
                n.r[6] = n.r[15];
                let b_taken = n.r[3] == 0u64;
                n.r[14] = n.r[5] & 0xFFu64;
                if b_taken {
                    cur_pc = 0x802DE4F4;
                } else {
                    cur_pc = 0x802DE4A8;
                }
            }
            0x802DE4A8 => {
                cyc += 5;
                n.r[2] = n.r[14];
                n.r[7] = 0x4u64;
                n.r[5] = 0x3u64;
                n.r[24] = n.r8((n.r[3] as u32).wrapping_add(0x32)) as u64;
                cur_pc = 0x802DE4B8;
            }
            0x802DE4B8 => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[24];
                if b_taken {
                    n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802DE4EC;
                } else {
                    cur_pc = 0x802DE4C0;
                }
            }
            0x802DE4C0 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[3] as u32).wrapping_add(0x31)) as u64;
                let b_taken = n.r[6] != n.r[25];
                if b_taken {
                    n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802DE4EC;
                } else {
                    cur_pc = 0x802DE4CC;
                }
            }
            0x802DE4CC => {
                cyc += 3;
                n.r[4] = n.r8((n.r[3] as u32).wrapping_add(0x35)) as u64;
                let b_taken = n.r[5] == n.r[4];
                if b_taken {
                    n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802DE4EC;
                } else {
                    cur_pc = 0x802DE4D8;
                }
            }
            0x802DE4D8 => {
                cyc += 2;
                let b_taken = n.r[7] == n.r[4];
                if b_taken {
                    n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802DE4EC;
                } else {
                    cur_pc = 0x802DE4E0;
                }
            }
            0x802DE4E0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[3];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE4E8 => {
                cyc += 2;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                cur_pc = 0x802DE4EC;
            }
            0x802DE4EC => {
                cyc += 2;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.r[24] = n.r8((n.r[3] as u32).wrapping_add(0x32)) as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DE4B8; return; }
                    cur_pc = 0x802DE4B8;
                } else {
                    cur_pc = 0x802DE4F4;
                }
            }
            0x802DE4F4 => {
                cyc += 3;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de500(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE500 => {
                cyc += 11;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = n.r[5] & 0xFFu64;
                n.r[15] = n.r[6] & 0xFFu64;
                n.r[24] = n.r[7] & 0xFFu64;
                n.r[7] = n.r[24];
                n.r[6] = n.r[15];
                let b_taken = n.r[3] == 0u64;
                n.r[5] = n.r[14];
                if b_taken {
                    cur_pc = 0x802DE568;
                } else {
                    cur_pc = 0x802DE52C;
                }
            }
            0x802DE52C => {
                cyc += 6;
                n.r[25] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x6C), n.r[25] as u32);
                n.w32(n.r[3] as u32, 0u32);
                n.r[8] = n.r32((n.r[4] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                    cur_pc = 0x802DE550;
                } else {
                    cur_pc = 0x802DE544;
                }
            }
            0x802DE544 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[4] as u32).wrapping_add(0x64), n.r[3] as u32);
                if b_taken {
                    cur_pc = 0x802DE554;
                } else {
                    cur_pc = 0x802DE54C;
                }
            }
            0x802DE54C => {
                cyc += 2;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                cur_pc = 0x802DE550;
            }
            0x802DE550 => {
                cyc += 2;
                n.w32(n.r[9] as u32, n.r[3] as u32);
                cur_pc = 0x802DE554;
            }
            0x802DE554 => {
                cyc += 6;
                n.w32((n.r[4] as u32).wrapping_add(0x68), n.r[3] as u32);
                n.w8((n.r[3] as u32).wrapping_add(0x31), n.r[7] as u8);
                n.w8((n.r[3] as u32).wrapping_add(0x32), n.r[5] as u8);
                n.w8((n.r[3] as u32).wrapping_add(0x33), n.r[6] as u8);
                n.w32((n.r[3] as u32).wrapping_add(0x14), n.r[3] as u32);
                cur_pc = 0x802DE568;
            }
            0x802DE568 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[3];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de570(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE570 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = n.r[7] & 0xFFu64;
                n.r[25] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[14] = n.r[5] & 0xFFu64;
                n.r[11] = n.r[6] & 0xFFu64;
                n.r[8] = n.r16((n.r[2] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[3] = 0x1u64;
                n.r[9] = n.r[14];
                let b_taken = (n.r[8] as i64) <= 0;
                n.r[5] = ((n.r[3] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE660; return;
                } else {
                    cur_pc = 0x802DE5AC;
                }
            }
            0x802DE5AC => {
                cyc += 2;
                let b_taken = (n.r[5] as i64) >= 0;
                n.r[13] = ((n.r[5] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DE5BC;
                } else {
                    cur_pc = 0x802DE5B4;
                }
            }
            0x802DE5B4 => {
                cyc += 3;
                n.r[1] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x802DE5BC;
            }
            0x802DE5BC => {
                cyc += 9;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[2] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[4] = n.r[13];
                n.r[6] = n.r32((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[6] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                    n.cycles = cyc; n.pc = 0x802DE620; return;
                } else {
                    cur_pc = 0x802DE5E0;
                }
            }
            0x802DE5E0 => {
                cyc += 4;
                n.r[24] = n.r8((n.r[6] as u32).wrapping_add(0x3)) as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                    n.cycles = cyc; n.pc = 0x802DE620; return;
                } else {
                    cur_pc = 0x802DE5F0;
                }
            }
            0x802DE5F0 => {
                cyc += 5;
                n.r[25] = n.r8(n.r[6] as u32) as u64;
                n.r[5] = n.r[11];
                n.r[1] = if (n.r[11] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                    n.cycles = cyc; n.pc = 0x802DE620; return;
                } else {
                    cur_pc = 0x802DE604;
                }
            }
            0x802DE604 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[6] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                    n.cycles = cyc; n.pc = 0x802DE620; return;
                } else {
                    cur_pc = 0x802DE614;
                }
            }
            0x802DE614 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[7];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de61c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE61C => {
                cyc += 2;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                cur_pc = 0x802DE620;
            }
            0x802DE620 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802DE648;
                } else {
                    cur_pc = 0x802DE628;
                }
            }
            0x802DE628 => {
                cyc += 4;
                n.r[13] = n.r8(n.r[6] as u32) as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[3] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                    cur_pc = 0x802DE654;
                } else {
                    cur_pc = 0x802DE638;
                }
            }
            0x802DE638 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[6] as u32).wrapping_add(0x3)) as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[3] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                    cur_pc = 0x802DE654;
                } else {
                    cur_pc = 0x802DE648;
                }
            }
            0x802DE648 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DE654;
                } else {
                    cur_pc = 0x802DE650;
                }
            }
            0x802DE650 => {
                cyc += 2;
                n.r[3] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802DE654;
            }
            0x802DE654 => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[5] = ((n.r[3] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DE5AC; return;
                } else {
                    cur_pc = 0x802DE660;
                }
            }
            0x802DE660 => {
                cyc += 3;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE66C => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.r[22] = n.r8((n.r[4] as u32).wrapping_add(0x8)) as u64;
                n.r[19] = n.r8((n.r[4] as u32).wrapping_add(0x9)) as u64;
                n.r[20] = n.r8((n.r[4] as u32).wrapping_add(0xA)) as u64;
                n.r[3] = n.r[22] & 0xF0u64;
                n.r[15] = ((n.r[3] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x61u64 { 1 } else { 0 };
                n.r[14] = n.r[22] & 0xFu64;
                let b_taken = n.r[1] == 0u64;
                n.r[22] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE74; return;
                } else {
                    cur_pc = 0x802DE698;
                }
            }
            0x802DE698 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x20E0)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de6b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE6B0 => {
                cyc += 2;
                let b_taken = n.r[20] == 0u64;
                if b_taken {
                    n.r[4] = n.r[17];
                    n.cycles = cyc; n.pc = 0x802DEA08; return;
                } else {
                    cur_pc = 0x802DE6B8;
                }
            }
            0x802DE6B8 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[17] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[4] = n.r[17];
                let b_taken = n.r[24] != n.r[1];
                n.r[5] = n.r[19] & 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE74; return;
                } else {
                    cur_pc = 0x802DE6CC;
                }
            }
            0x802DE6CC => {
                cyc += 3;
                n.r[6] = n.r[20] & 0xFFu64;
                n.r[31] = 0xFFFFFFFF802DE6D8u64;
                n.r[7] = n.r[22] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x802DE570; return;
            }
            0x802DE6D8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[23] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE74; return;
                } else {
                    cur_pc = 0x802DE6E0;
                }
            }
            0x802DE6E0 => {
                cyc += 12;
                n.r[25] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[30] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = n.r[17];
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x8)) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x9E), 0u64 as u16);
                n.w8((n.r[29] as u32).wrapping_add(0xA0), 0u64 as u8);
                n.r[5] = n.r[19] & 0xFFu64;
                n.r[6] = n.r[20] & 0xFFu64;
                n.r[7] = n.r[22] & 0xFFu64;
                n.r[31] = 0xFFFFFFFF802DE710u64;
                n.w16((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u16);
                n.cycles = cyc; n.pc = 0x802DE500; return;
            }
            0x802DE710 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[16] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE74; return;
                } else {
                    cur_pc = 0x802DE718;
                }
            }
            0x802DE718 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.r[31] = 0xFFFFFFFF802DE72Cu64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D70A8; return;
            }
            0x802DE72C => {
                cyc += 9;
                n.w32((n.r[16] as u32).wrapping_add(0x20), n.r[23] as u32);
                n.w8((n.r[16] as u32).wrapping_add(0x34), 0u64 as u8);
                n.r[24] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[21] = 0x2u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0xB)) as u64;
                n.r[1] = if (n.r[14] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.w8((n.r[16] as u32).wrapping_add(0x35), 0u64 as u8);
                    n.cycles = cyc; n.pc = 0x802DE75C; return;
                } else {
                    cur_pc = 0x802DE750;
                }
            }
            0x802DE750 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[16] as u32).wrapping_add(0x35), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE75C; return;
                } else {
                    cur_pc = 0x802DE758;
                }
            }
            0x802DE758 => {
                cyc += 2;
                n.w8((n.r[16] as u32).wrapping_add(0x35), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802DE75C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de75c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE75C => {
                cyc += 13;
                n.r[2] = n.r32((n.r[23] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.r[14] = n.r8((n.r[2] as u32).wrapping_add(0x5)) as i8 as i64 as u64;
                n.r[24] = ((n.r[19] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DE790u64;
                n.r[4] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7610; return;
            }
            0x802DE790 => {
                cyc += 19;
                n.fpu_swc1(0, (n.r[16] as u32).wrapping_add(0x28));
                n.r[25] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0xC)) as u64;
                n.w8((n.r[16] as u32).wrapping_add(0x30), n.r[14] as u8);
                n.r[24] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[17] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.w8((n.r[16] as u32).wrapping_add(0x37), 0u64 as u8);
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[24] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[18] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x8C));
                n.r[6] = n.r8((n.r[18] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.r[24] = n.fpu_cfc1(31);
                    n.cycles = cyc; n.pc = 0x802DE840; return;
                } else {
                    cur_pc = 0x802DE7DC;
                }
            }
            0x802DE7DC => {
                cyc += 3;
                n.r[2] = n.r32((n.r[17] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[24] = n.fpu_cfc1(31);
                    n.cycles = cyc; n.pc = 0x802DE840; return;
                } else {
                    cur_pc = 0x802DE7E8;
                }
            }
            0x802DE7E8 => {
                cyc += 8;
                n.r[25] = n.r8((n.r[18] as u32).wrapping_add(0x6)) as u64;
                n.r[7] = n.r8((n.r[18] as u32).wrapping_add(0x5)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[14] = n.r8((n.r[18] as u32).wrapping_add(0x7)) as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                let j_tgt = n.r[2] as u32;
                n.r[31] = 0xFFFFFFFF802DE808u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE808 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = 0x16u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE83C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DE810; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de810(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE810 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xB4), n.r[24] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[16] as u32);
                n.r[4] = ((n.r[17] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[6] = n.r[2];
                n.r[31] = 0xFFFFFFFF802DE830u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802DE830 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x37)) as u64;
                n.r[14] = n.r[25] | 0x1u64;
                n.w8((n.r[16] as u32).wrapping_add(0x37), n.r[14] as u8);
                cur_pc = 0x802DE83C;
            }
            0x802DE83C => {
                cyc += 2;
                n.r[24] = n.fpu_cfc1(31);
                cur_pc = 0x802DE840;
            }
            0x802DE840 => {
                cyc += 10;
                n.r[15] = 0x1u64;
                n.fpu_ctc1(31, n.r[15] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x8C));
                n.r[1] = 0x4F000000u64;
                n.fpu_s(36, 8, 6, 0);
                n.r[15] = n.fpu_cfc1(31);
                n.r[15] = n.r[15] & 0x78u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.r[15] = n.fpu_mfc1(8);
                    n.cycles = cyc; n.pc = 0x802DE8B0; return;
                } else {
                    cur_pc = 0x802DE868;
                }
            }
            0x802DE868 => {
                cyc += 11;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[15] = 0x1u64;
                n.fpu_s(1, 8, 6, 8);
                n.fpu_ctc1(31, n.r[15] as u32);
                n.fpu_s(36, 8, 8, 0);
                n.r[15] = n.fpu_cfc1(31);
                n.r[15] = n.r[15] & 0x78u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802DE8A4;
                } else {
                    cur_pc = 0x802DE894;
                }
            }
            0x802DE894 => {
                cyc += 4;
                n.r[15] = n.fpu_mfc1(8);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = n.r[15] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE8BC; return;
                } else {
                    cur_pc = 0x802DE8A4;
                }
            }
            0x802DE8A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE8BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DE8AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de8ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE8AC => {
                cyc += 2;
                n.r[15] = n.fpu_mfc1(8);
                cur_pc = 0x802DE8B0;
            }
            0x802DE8B0 => {
                cyc += 3;
                let b_taken = (n.r[15] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DE8A4; return;
                } else {
                    cur_pc = 0x802DE8BC;
                }
            }
            0x802DE8BC => {
                cyc += 9;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.w8((n.r[16] as u32).wrapping_add(0x36), n.r[15] as u8);
                n.fpu_ctc1(31, n.r[24] as u32);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x8C));
                n.r[6] = n.r8((n.r[18] as u32).wrapping_add(0x8)) as u64;
                n.r[21] = ((n.r[17] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x8C));
                    n.cycles = cyc; n.pc = 0x802DE948; return;
                } else {
                    cur_pc = 0x802DE8E0;
                }
            }
            0x802DE8E0 => {
                cyc += 3;
                n.r[2] = n.r32((n.r[17] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x8C));
                    n.cycles = cyc; n.pc = 0x802DE948; return;
                } else {
                    cur_pc = 0x802DE8EC;
                }
            }
            0x802DE8EC => {
                cyc += 8;
                n.r[25] = n.r8((n.r[18] as u32).wrapping_add(0xA)) as u64;
                n.r[7] = n.r8((n.r[18] as u32).wrapping_add(0x9)) as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[14] = n.r8((n.r[18] as u32).wrapping_add(0xB)) as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                let j_tgt = n.r[2] as u32;
                n.r[31] = 0xFFFFFFFF802DE90Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DE90C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = 0x17u64;
                if b_taken {
                    cur_pc = 0x802DE944;
                } else {
                    cur_pc = 0x802DE914;
                }
            }
            0x802DE914 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xB4), n.r[24] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[16] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0xC0), n.r[22] as u8);
                n.r[4] = n.r[21];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[6] = n.r[2];
                n.r[31] = 0xFFFFFFFF802DE938u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802DE938 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x37)) as u64;
                n.r[14] = n.r[25] | 0x2u64;
                n.w8((n.r[16] as u32).wrapping_add(0x37), n.r[14] as u8);
                cur_pc = 0x802DE944;
            }
            0x802DE944 => {
                cyc += 2;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x8C));
                n.cycles = cyc; n.pc = 0x802DE948; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de948(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE948 => {
                cyc += 14;
                n.fpu_lwc1(8, (n.r[16] as u32).wrapping_add(0x28));
                n.r[4] = n.r[16];
                n.fpu_swc1(4, (n.r[16] as u32).wrapping_add(0x2C));
                n.r[24] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[16] as u32).wrapping_add(0x2C));
                n.r[5] = n.r[17];
                n.r[2] = ((n.r[24] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[2] as u32).wrapping_add(0xC));
                n.r[18] = n.r8((n.r[2] as u32).wrapping_add(0xA)) as u64;
                n.fpu_s(2, 10, 6, 8);
                n.fpu_s(2, 20, 10, 4);
                n.r[31] = 0xFFFFFFFF802DE980u64;
                n.cycles = cyc; n.pc = 0x802DE444; return;
            }
            0x802DE980 => {
                cyc += 4;
                n.r[20] = n.r[2] & 0xFFu64;
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802DE990u64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802DE990 => {
                cyc += 11;
                n.r[15] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[19] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[7] = n.fpu_mfc1(20);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[2] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DE9BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[19] as u32);
                n.cycles = cyc; n.pc = 0x802DF7B0; return;
            }
            0x802DE9BC => {
                cyc += 16;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = 0x6u64;
                n.w16((n.r[29] as u32).wrapping_add(0xB4), n.r[25] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[14] as u32);
                n.r[24] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[4] = n.r[21];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[24] as u32).wrapping_add(0xD)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xC0), n.r[15] as u8);
                n.r[25] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[14] as u32);
                n.r[24] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[19] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DE9FCu64;
                n.r[6] = n.r[19];
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802de9fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DE9FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEA04;
                }
            }
            0x802DEA04 => {
                cyc += 2;
                n.r[4] = n.r[17];
                cur_pc = 0x802DEA08;
            }
            0x802DEA08 => {
                cyc += 3;
                n.r[5] = n.r[19] & 0xFFu64;
                n.r[31] = 0xFFFFFFFF802DEA14u64;
                n.r[6] = n.r[22] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x802DE48C; return;
            }
            0x802DEA14 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[16] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE74; return;
                } else {
                    cur_pc = 0x802DEA1C;
                }
            }
            0x802DEA1C => {
                cyc += 5;
                n.r[15] = n.r8((n.r[2] as u32).wrapping_add(0x35)) as u64;
                n.r[22] = 0x2u64;
                n.r[25] = 0x4u64;
                let b_taken = n.r[22] != n.r[15];
                n.r[4] = n.r[17];
                if b_taken {
                    cur_pc = 0x802DEA38;
                } else {
                    cur_pc = 0x802DEA30;
                }
            }
            0x802DEA30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[2] as u32).wrapping_add(0x35), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE74; return;
                } else {
                    cur_pc = 0x802DEA38;
                }
            }
            0x802DEA38 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[30] = 0x3u64;
                n.w8((n.r[16] as u32).wrapping_add(0x35), n.r[30] as u8);
                n.r[24] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DEA54u64;
                n.r[6] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE0AC; return;
            }
            0x802DEA54 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEA5C;
                }
            }
            0x802DEA5C => {
                cyc += 4;
                n.r[4] = n.r[17];
                n.r[5] = n.r[19] & 0xFFu64;
                n.r[31] = 0xFFFFFFFF802DEA6Cu64;
                n.r[6] = n.r[22] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x802DE48C; return;
            }
            0x802DEA6C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[16] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DEA74; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dea74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DEA74 => {
                cyc += 4;
                n.w8((n.r[2] as u32).wrapping_add(0x33), n.r[20] as u8);
                n.r[4] = n.r[2];
                n.r[31] = 0xFFFFFFFF802DEA84u64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802DEA84 => {
                cyc += 7;
                n.r[3] = n.r32((n.r[17] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[6] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[4] = ((n.r[25] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) < 0;
                n.r[6] = n.r[15];
                if b_taken {
                    cur_pc = 0x802DEAA8;
                } else {
                    cur_pc = 0x802DEAA0;
                }
            }
            0x802DEAA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[4];
                if b_taken {
                    cur_pc = 0x802DEAAC;
                } else {
                    cur_pc = 0x802DEAA8;
                }
            }
            0x802DEAA8 => {
                cyc += 2;
                n.r[2] = 0x3E8u64;
                cur_pc = 0x802DEAAC;
            }
            0x802DEAAC => {
                cyc += 4;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DEABCu64;
                n.r[7] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802DEABC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEAC4;
                }
            }
            0x802DEAC4 => {
                cyc += 3;
                n.r[16] = n.r32((n.r[17] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEAD0;
                }
            }
            0x802DEAD0 => {
                cyc += 3;
                n.r[18] = n.r[22];
                n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802DEAD8;
            }
            0x802DEAD8 => {
                cyc += 4;
                n.r[4] = n.r[16];
                n.r[5] = n.r[17];
                let b_taken = n.r[18] != n.r[14];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEB2C; return;
                } else {
                    cur_pc = 0x802DEAE8;
                }
            }
            0x802DEAE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DEAF0u64;
                n.w8((n.r[16] as u32).wrapping_add(0x33), n.r[19] as u8);
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802deaf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DEAF0 => {
                cyc += 7;
                n.r[3] = n.r32((n.r[17] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[6] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[4] = ((n.r[15] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) < 0;
                n.r[6] = n.r[24];
                if b_taken {
                    cur_pc = 0x802DEB14;
                } else {
                    cur_pc = 0x802DEB0C;
                }
            }
            0x802DEB0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[4];
                if b_taken {
                    cur_pc = 0x802DEB18;
                } else {
                    cur_pc = 0x802DEB14;
                }
            }
            0x802DEB14 => {
                cyc += 2;
                n.r[2] = 0x3E8u64;
                cur_pc = 0x802DEB18;
            }
            0x802DEB18 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DEB28u64;
                n.r[7] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802DEB28 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802DEB2C;
            }
            0x802DEB2C => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    n.cycles = cyc; n.pc = 0x802DEAD8; return;
                } else {
                    cur_pc = 0x802DEB34;
                }
            }
            0x802DEB34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEB3C;
                }
            }
            0x802DEB3C => {
                cyc += 3;
                n.r[1] = if (n.r[19] as i64) < (65i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[2] = n.r[19];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEB64; return;
                } else {
                    cur_pc = 0x802DEB48;
                }
            }
            0x802DEB48 => {
                cyc += 3;
                n.r[1] = 0x5Bu64;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x5Du64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DED58; return;
                } else {
                    cur_pc = 0x802DEB54;
                }
            }
            0x802DEB54 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DEB5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802deb5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DEB5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEB64;
                }
            }
            0x802DEB64 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (28i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[25] = ((n.r[2] as u32).wrapping_add(0xFFFFFFF9)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DEB84;
                } else {
                    cur_pc = 0x802DEB70;
                }
            }
            0x802DEB70 => {
                cyc += 3;
                n.r[1] = 0x40u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.r[15] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DECAC; return;
                } else {
                    cur_pc = 0x802DEB7C;
                }
            }
            0x802DEB7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEB84;
                }
            }
            0x802DEB84 => {
                cyc += 3;
                n.r[1] = if n.r[25] < 0x15u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE74; return;
                } else {
                    cur_pc = 0x802DEB90;
                }
            }
            0x802DEB90 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[1] as u32).wrapping_sub(0x1F5C)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DEBA4 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x7), n.r[20] as u8);
                n.r[16] = n.r32((n.r[17] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEBC0;
                }
            }
            0x802DEBC0 => {
                cyc += 3;
                n.r[18] = n.r[22];
                n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802DEBC8;
            }
            0x802DEBC8 => {
                cyc += 3;
                n.r[4] = n.r[16];
                let b_taken = n.r[18] != n.r[25];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEBF0; return;
                } else {
                    cur_pc = 0x802DEBD4;
                }
            }
            0x802DEBD4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DEBDCu64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x802DE444; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802debdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DEBDC => {
                cyc += 4;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DEBECu64;
                n.r[6] = n.r[2] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x802D7320; return;
            }
            0x802DEBEC => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802DEBF0;
            }
            0x802DEBF0 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    n.cycles = cyc; n.pc = 0x802DEBC8; return;
                } else {
                    cur_pc = 0x802DEBF8;
                }
            }
            0x802DEBF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEC00;
                }
            }
            0x802DEC00 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x9), n.r[20] as u8);
                n.r[16] = n.r32((n.r[17] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEC1C;
                }
            }
            0x802DEC1C => {
                cyc += 4;
                n.r[18] = n.r[22];
                n.r[19] = 0x3u64;
                n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802DEC28;
            }
            0x802DEC28 => {
                cyc += 2;
                let b_taken = n.r[18] != n.r[25];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEC84; return;
                } else {
                    cur_pc = 0x802DEC30;
                }
            }
            0x802DEC30 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x34)) as u64;
                n.r[4] = n.r[16];
                let b_taken = n.r[19] == n.r[14];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEC84; return;
                } else {
                    cur_pc = 0x802DEC40;
                }
            }
            0x802DEC40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DEC48u64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802DEC48 => {
                cyc += 7;
                n.r[3] = n.r32((n.r[17] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[6] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[4] = ((n.r[15] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) < 0;
                n.r[6] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEC6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DEC64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dec64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DEC64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[4];
                if b_taken {
                    cur_pc = 0x802DEC70;
                } else {
                    cur_pc = 0x802DEC6C;
                }
            }
            0x802DEC6C => {
                cyc += 2;
                n.r[2] = 0x3E8u64;
                cur_pc = 0x802DEC70;
            }
            0x802DEC70 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DEC80u64;
                n.r[7] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802DEC80 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802DEC84;
            }
            0x802DEC84 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    n.cycles = cyc; n.pc = 0x802DEC28; return;
                } else {
                    cur_pc = 0x802DEC8C;
                }
            }
            0x802DEC8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEC94;
                }
            }
            0x802DEC94 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[24] as u32).wrapping_add(0x8), n.r[20] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE74; return;
                } else {
                    cur_pc = 0x802DECA8;
                }
            }
            0x802DECA8 => {
                cyc += 2;
                n.r[15] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                cur_pc = 0x802DECAC;
            }
            0x802DECAC => {
                cyc += 6;
                n.r[25] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0xB), n.r[20] as u8);
                n.r[16] = n.r32((n.r[17] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DECC4;
                }
            }
            0x802DECC4 => {
                cyc += 8;
                n.r[18] = n.r[22];
                n.r[22] = 0x2u64;
                n.r[30] = 0x3u64;
                n.r[23] = 0x4u64;
                n.r[21] = 0x2u64;
                n.r[19] = 0x3u64;
                n.r[24] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                n.cycles = cyc; n.pc = 0x802DECE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dece0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DECE0 => {
                cyc += 2;
                let b_taken = n.r[18] != n.r[24];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DED48; return;
                } else {
                    cur_pc = 0x802DECE8;
                }
            }
            0x802DECE8 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x35)) as u64;
                n.r[1] = if (n.r[20] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[19] == n.r[2];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DED48; return;
                } else {
                    cur_pc = 0x802DECF8;
                }
            }
            0x802DECF8 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802DED10;
                } else {
                    cur_pc = 0x802DED00;
                }
            }
            0x802DED00 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DED48; return;
                } else {
                    cur_pc = 0x802DED08;
                }
            }
            0x802DED08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[16] as u32).wrapping_add(0x35), n.r[21] as u8);
                if b_taken {
                    cur_pc = 0x802DED44;
                } else {
                    cur_pc = 0x802DED10;
                }
            }
            0x802DED10 => {
                cyc += 2;
                let b_taken = n.r[22] != n.r[2];
                if b_taken {
                    cur_pc = 0x802DED20;
                } else {
                    cur_pc = 0x802DED18;
                }
            }
            0x802DED18 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[16] as u32).wrapping_add(0x35), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x802DED44;
                } else {
                    cur_pc = 0x802DED20;
                }
            }
            0x802DED20 => {
                cyc += 2;
                let b_taken = n.r[23] != n.r[2];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DED48; return;
                } else {
                    cur_pc = 0x802DED28;
                }
            }
            0x802DED28 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w8((n.r[16] as u32).wrapping_add(0x35), n.r[30] as u8);
                n.r[4] = n.r[17];
                n.r[25] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DED44u64;
                n.r[6] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE0AC; return;
            }
            0x802DED44 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DED48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ded48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DED48 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[24] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    n.cycles = cyc; n.pc = 0x802DECE0; return;
                } else {
                    cur_pc = 0x802DED50;
                }
            }
            0x802DED50 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DED58;
                }
            }
            0x802DED58 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0xA), n.r[20] as u8);
                n.r[16] = n.r32((n.r[17] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DED74;
                }
            }
            0x802DED74 => {
                cyc += 3;
                n.r[18] = n.r[22];
                n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802DED7C;
            }
            0x802DED7C => {
                cyc += 4;
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r[20] & 0xFFu64;
                let b_taken = n.r[18] != n.r[25];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    cur_pc = 0x802DED98;
                } else {
                    cur_pc = 0x802DED8C;
                }
            }
            0x802DED8C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DED94u64;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7440; return;
            }
            0x802DED94 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802DED98;
            }
            0x802DED98 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[25] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DED7C; return; }
                    cur_pc = 0x802DED7C;
                } else {
                    cur_pc = 0x802DEDA0;
                }
            }
            0x802DEDA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEDA8;
                }
            }
            0x802DEDA8 => {
                cyc += 9;
                n.r[2] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[19] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = n.r[17];
                n.r[14] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[6] = n.r[22];
                n.r[15] = ((n.r[2] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[19] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DEDCC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dedcc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DEDCC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DEDD4u64;
                n.r[5] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDE70; return;
            }
            0x802DEDD4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEDDC;
                }
            }
            0x802DEDDC => {
                cyc += 11;
                n.r[25] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[30] = ((n.r[22] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[20] as u32) << 7) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0xFFFFE000)) as i32 as i64 as u64;
                n.multu(n.r[24] as u32, n.r[14] as u32);
                n.r[4] = n.lo;
                let b_taken = (n.r[4] as i64) >= 0;
                n.r[15] = ((n.r[4] as i32) >> 13) as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DEE10;
                } else {
                    cur_pc = 0x802DEE08;
                }
            }
            0x802DEE08 => {
                cyc += 3;
                n.r[1] = ((n.r[4] as u32).wrapping_add(0x1FFF)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 13) as i64 as u64;
                cur_pc = 0x802DEE10;
            }
            0x802DEE10 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DEE18u64;
                n.r[4] = n.r[15];
                n.cycles = cyc; n.pc = 0x802D7610; return;
            }
            0x802DEE18 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_s(6, 20, 0, 0);
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[24] as u32).wrapping_add(0xC));
                n.r[16] = n.r32((n.r[17] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEE78; return;
                } else {
                    cur_pc = 0x802DEE34;
                }
            }
            0x802DEE34 => {
                cyc += 3;
                n.r[18] = n.r[22];
                n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                cur_pc = 0x802DEE3C;
            }
            0x802DEE3C => {
                cyc += 2;
                let b_taken = n.r[18] != n.r[14];
                if b_taken {
                    n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DEE6C; return;
                } else {
                    cur_pc = 0x802DEE44;
                }
            }
            0x802DEE44 => {
                cyc += 9;
                n.fpu_lwc1(6, (n.r[16] as u32).wrapping_add(0x28));
                n.fpu_lwc1(10, (n.r[16] as u32).wrapping_add(0x2C));
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 6, 20);
                n.r[5] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 8, 10);
                n.r[6] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802DEE68u64;
                n.cycles = cyc; n.pc = 0x802D73B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dee68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DEE68 => {
                cyc += 2;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802DEE6C;
            }
            0x802DEE6C => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.r[14] = n.r8((n.r[16] as u32).wrapping_add(0x31)) as u64;
                    n.cycles = cyc; n.pc = 0x802DEE3C; return;
                } else {
                    cur_pc = 0x802DEE74;
                }
            }
            0x802DEE74 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x802DEE78;
            }
            0x802DEE78 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DEE84 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DEE8C => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[18] as u32);
                n.r[14] = ((n.r[4] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[18] = n.r[4];
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[30] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x18));
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[21] = ((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                cur_pc = 0x802DEECC;
            }
            0x802DEECC => {
                cyc += 4;
                n.r[15] = n.r16((n.r[18] as u32).wrapping_add(0x38)) as u64;
                n.r[1] = if n.r[15] < 0x18u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF45C; return;
                } else {
                    cur_pc = 0x802DEEDC;
                }
            }
            0x802DEEDC => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x1F08)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DEEF0 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.r[4] = n.r[21];
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DEEFC;
                }
            }
            0x802DEEFC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DEF04u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E4024; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802def04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DEF04 => {
                cyc += 5;
                n.r[2] = n.r16((n.r[29] as u32).wrapping_add(0x88)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[17] = n.r[18];
                let b_taken = n.r[2] == n.r[1];
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802DEF38;
                } else {
                    cur_pc = 0x802DEF18;
                }
            }
            0x802DEF18 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[5] = n.r[18];
                if b_taken {
                    cur_pc = 0x802DEF5C;
                } else {
                    cur_pc = 0x802DEF24;
                }
            }
            0x802DEF24 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[24] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEF74; return;
                } else {
                    cur_pc = 0x802DEF30;
                }
            }
            0x802DEF30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DEF38;
                }
            }
            0x802DEF38 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[18] as u32);
                n.r[31] = 0xFFFFFFFF802DEF44u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[21] as u32);
                n.cycles = cyc; n.pc = 0x802DE66C; return;
            }
            0x802DEF44 => {
                cyc += 4;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DEF54u64;
                n.r[4] = n.r[18];
                n.cycles = cyc; n.pc = 0x802DE2F0; return;
            }
            0x802DEF54 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DEF5C;
                }
            }
            0x802DEF5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DEF64u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE3CC; return;
            }
            0x802DEF64 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DEF6Cu64;
                n.r[4] = n.r[18];
                n.cycles = cyc; n.pc = 0x802DE2F0; return;
            }
            0x802DEF6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DEF74; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802def74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DEF74 => {
                cyc += 8;
                n.w32((n.r[18] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.r[25] = 0x10u64;
                n.r[6] = 0x7FFF0000u64;
                n.w16((n.r[29] as u32).wrapping_add(0x88), n.r[25] as u16);
                n.r[6] = n.r[6] | 0xFFFFu64;
                n.r[4] = n.r[21];
                n.r[31] = 0xFFFFFFFF802DEF94u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802DEF94 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DEF9C;
                }
            }
            0x802DEF9C => {
                cyc += 6;
                n.r[14] = 0x9u64;
                n.w16((n.r[29] as u32).wrapping_add(0xBC), n.r[14] as u16);
                n.r[6] = n.r32((n.r[18] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r[21];
                n.r[31] = 0xFFFFFFFF802DEFB4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802DEFB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DEFBC;
                }
            }
            0x802DEFBC => {
                cyc += 4;
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DEFCCu64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D74E0; return;
            }
            0x802DEFCC => {
                cyc += 3;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DEFD8u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D7560; return;
            }
            0x802DEFD8 => {
                cyc += 5;
                n.r[17] = n.r32((n.r[16] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = n.r[18];
                n.r[15] = n.r8((n.r[17] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.r[4] = n.r[18];
                    cur_pc = 0x802DEFF8;
                } else {
                    cur_pc = 0x802DEFEC;
                }
            }
            0x802DEFEC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DEFF4u64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x802DF4B0; return;
            }
            0x802DEFF4 => {
                cyc += 2;
                n.r[4] = n.r[18];
                cur_pc = 0x802DEFF8;
            }
            0x802DEFF8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DF000u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DE280; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF000 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF008;
                }
            }
            0x802DF008 => {
                cyc += 6;
                n.r[16] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0x1u64;
                n.r[17] = n.r32((n.r[16] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[17] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.r[14] = n.r8((n.r[18] as u32).wrapping_add(0x44)) as u64;
                    cur_pc = 0x802DF028;
                } else {
                    cur_pc = 0x802DF020;
                }
            }
            0x802DF020 => {
                cyc += 3;
                n.w8((n.r[17] as u32).wrapping_add(0x34), n.r[25] as u8);
                n.r[14] = n.r8((n.r[18] as u32).wrapping_add(0x44)) as u64;
                cur_pc = 0x802DF028;
            }
            0x802DF028 => {
                cyc += 8;
                n.r[19] = n.r32((n.r[18] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[4] = n.r[17];
                n.w8((n.r[17] as u32).wrapping_add(0x30), n.r[14] as u8);
                n.r[15] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[5] = n.r[18];
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DF048u64;
                n.w32((n.r[17] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802DF048 => {
                cyc += 7;
                n.r[6] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[6] = n.r[25];
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = n.r[16];
                n.r[31] = 0xFFFFFFFF802DF064u64;
                n.r[7] = n.r[19];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802DF064 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF06C;
                }
            }
            0x802DF06C => {
                cyc += 6;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[18] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DF084u64;
                n.r[4] = n.r[20];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df084(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF084 => {
                cyc += 14;
                n.r[14] = n.fpu_cfc1(31);
                n.r[15] = 0x1u64;
                n.fpu_ctc1(31, n.r[15] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xA8));
                n.r[19] = n.r[2];
                n.r[1] = 0x4F000000u64;
                n.fpu_s(36, 6, 4, 0);
                n.r[4] = n.r[17];
                n.r[5] = n.r[18];
                n.r[15] = n.fpu_cfc1(31);
                n.r[15] = n.r[15] & 0x78u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.r[15] = n.fpu_mfc1(6);
                    cur_pc = 0x802DF104;
                } else {
                    cur_pc = 0x802DF0BC;
                }
            }
            0x802DF0BC => {
                cyc += 11;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[15] = 0x1u64;
                n.fpu_s(1, 6, 4, 6);
                n.fpu_ctc1(31, n.r[15] as u32);
                n.fpu_s(36, 6, 6, 0);
                n.r[15] = n.fpu_cfc1(31);
                n.r[15] = n.r[15] & 0x78u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802DF0F8;
                } else {
                    cur_pc = 0x802DF0E8;
                }
            }
            0x802DF0E8 => {
                cyc += 4;
                n.r[15] = n.fpu_mfc1(6);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = n.r[15] | n.r[1];
                if b_taken {
                    cur_pc = 0x802DF110;
                } else {
                    cur_pc = 0x802DF0F8;
                }
            }
            0x802DF0F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802DF110;
                } else {
                    cur_pc = 0x802DF100;
                }
            }
            0x802DF100 => {
                cyc += 2;
                n.r[15] = n.fpu_mfc1(6);
                cur_pc = 0x802DF104;
            }
            0x802DF104 => {
                cyc += 3;
                let b_taken = (n.r[15] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DF0F8; return; }
                    cur_pc = 0x802DF0F8;
                } else {
                    cur_pc = 0x802DF110;
                }
            }
            0x802DF110 => {
                cyc += 3;
                n.fpu_ctc1(31, n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF802DF11Cu64;
                n.w8((n.r[17] as u32).wrapping_add(0x36), n.r[15] as u8);
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df11c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF11C => {
                cyc += 7;
                n.r[3] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[17] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[6] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[4] = ((n.r[25] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) < 0;
                n.r[6] = n.r[24];
                if b_taken {
                    cur_pc = 0x802DF140;
                } else {
                    cur_pc = 0x802DF138;
                }
            }
            0x802DF138 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[4];
                if b_taken {
                    cur_pc = 0x802DF144;
                } else {
                    cur_pc = 0x802DF140;
                }
            }
            0x802DF140 => {
                cyc += 2;
                n.r[2] = 0x3E8u64;
                cur_pc = 0x802DF144;
            }
            0x802DF144 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DF154u64;
                n.r[7] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802DF154 => {
                cyc += 8;
                n.r[14] = 0x16u64;
                n.w16((n.r[29] as u32).wrapping_add(0xBC), n.r[14] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[20] as u32);
                n.r[4] = n.r[21];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DF174u64;
                n.r[6] = n.r[19];
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802DF174 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF17C;
                }
            }
            0x802DF17C => {
                cyc += 7;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[18] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[18] as u32).wrapping_add(0x44)) as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DF198u64;
                n.r[4] = n.r[20];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df198(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF198 => {
                cyc += 16;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xA8));
                n.fpu_lwc1(4, (n.r[17] as u32).wrapping_add(0x28));
                n.r[24] = ((n.r[16] as u32) << 4) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[17] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(6, (n.r[17] as u32).wrapping_add(0x2C));
                n.r[15] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[19] = n.r[2];
                n.fpu_s(2, 8, 4, 6);
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0xC));
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 10, 8);
                n.r[6] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF802DF1D8u64;
                n.cycles = cyc; n.pc = 0x802D73B0; return;
            }
            0x802DF1D8 => {
                cyc += 9;
                n.r[25] = 0x17u64;
                n.w16((n.r[29] as u32).wrapping_add(0xBC), n.r[25] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[20] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0xC8), n.r[16] as u8);
                n.r[4] = n.r[21];
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DF1FCu64;
                n.r[6] = n.r[19];
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802DF1FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF204;
                }
            }
            0x802DF204 => {
                cyc += 5;
                n.r[17] = n.r[18];
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[18] as u32);
                n.r[31] = 0xFFFFFFFF802DF218u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[21] as u32);
                n.cycles = cyc; n.pc = 0x802DE66C; return;
            }
            0x802DF218 => {
                cyc += 3;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF45C; return;
                } else {
                    cur_pc = 0x802DF224;
                }
            }
            0x802DF224 => {
                cyc += 3;
                n.r[5] = n.r[18];
                n.r[31] = 0xFFFFFFFF802DF230u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DE3CC; return;
            }
            0x802DF230 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF238;
                }
            }
            0x802DF238 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[18] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[24] = 0x1u64;
                let b_taken = n.r[15] == n.r[1];
                n.r[4] = n.r[18];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF45C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DF24C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df24c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF24C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DF254u64;
                n.w32((n.r[18] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802DE2F0; return;
            }
            0x802DF254 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF25C;
                }
            }
            0x802DF25C => {
                cyc += 4;
                n.r[14] = n.r32((n.r[18] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.r[4] = n.r[21];
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF26C;
                }
            }
            0x802DF26C => {
                cyc += 3;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.r[16] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF2C0; return;
                } else {
                    cur_pc = 0x802DF278;
                }
            }
            0x802DF278 => {
                cyc += 3;
                n.r[5] = n.r[16];
                n.r[31] = 0xFFFFFFFF802DF284u64;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D74E0; return;
            }
            0x802DF284 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DF290u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D7560; return;
            }
            0x802DF290 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[17] as u32).wrapping_add(0x37)) as u64;
                n.r[4] = n.r[18];
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.r[4] = n.r[18];
                    cur_pc = 0x802DF2AC;
                } else {
                    cur_pc = 0x802DF2A0;
                }
            }
            0x802DF2A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DF2A8u64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x802DF4B0; return;
            }
            0x802DF2A8 => {
                cyc += 2;
                n.r[4] = n.r[18];
                cur_pc = 0x802DF2AC;
            }
            0x802DF2AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DF2B4u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DE280; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df2b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF2B4 => {
                cyc += 3;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    n.r[16] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DF278; return;
                } else {
                    cur_pc = 0x802DF2C0;
                }
            }
            0x802DF2C0 => {
                cyc += 3;
                n.w32((n.r[18] as u32).wrapping_add(0x1C), 0u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[18] as u32).wrapping_add(0x2C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF45C; return;
                } else {
                    cur_pc = 0x802DF2CC;
                }
            }
            0x802DF2CC => {
                cyc += 5;
                n.r[15] = n.r32((n.r[18] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[4] = n.r[21];
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.r[4] = n.r[21];
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF2E0;
                }
            }
            0x802DF2E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DF2E8u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x802D6B70; return;
            }
            0x802DF2E8 => {
                cyc += 3;
                n.r[4] = n.r[21];
                n.r[31] = 0xFFFFFFFF802DF2F4u64;
                n.r[5] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802D6B70; return;
            }
            0x802DF2F4 => {
                cyc += 3;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.r[16] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF330; return;
                } else {
                    cur_pc = 0x802DF300;
                }
            }
            0x802DF300 => {
                cyc += 4;
                n.r[5] = n.r[16];
                n.r[4] = n.r[18];
                n.r[31] = 0xFFFFFFFF802DF310u64;
                n.r[6] = 0xC350u64;
                n.cycles = cyc; n.pc = 0x802DE1D8; return;
            }
            0x802DF310 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[4] = n.r[18];
                if b_taken {
                    cur_pc = 0x802DF324;
                } else {
                    cur_pc = 0x802DF318;
                }
            }
            0x802DF318 => {
                cyc += 3;
                n.r[5] = n.r[16];
                n.r[31] = 0xFFFFFFFF802DF324u64;
                n.r[6] = 0xC350u64;
                n.cycles = cyc; n.pc = 0x802DE0AC; return;
            }
            0x802DF324 => {
                cyc += 3;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    n.r[16] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DF300; return; }
                    cur_pc = 0x802DF300;
                } else {
                    n.cycles = cyc; n.pc = 0x802DF330; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df330(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF330 => {
                cyc += 9;
                n.r[24] = 0x2u64;
                n.w32((n.r[18] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.r[14] = 0x10u64;
                n.r[6] = 0x7FFF0000u64;
                n.w16((n.r[29] as u32).wrapping_add(0xBC), n.r[14] as u16);
                n.r[6] = n.r[6] | 0xFFFFu64;
                n.r[4] = n.r[21];
                n.r[31] = 0xFFFFFFFF802DF354u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x802DF354 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF35C;
                }
            }
            0x802DF35C => {
                cyc += 4;
                n.r[17] = n.r32((n.r[18] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[18] as u32).wrapping_add(0x3C)) as i16 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.w16((n.r[18] as u32).wrapping_add(0x32), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF45C; return;
                } else {
                    cur_pc = 0x802DF36C;
                }
            }
            0x802DF36C => {
                cyc += 2;
                n.r[4] = n.r[17];
                cur_pc = 0x802DF370;
            }
            0x802DF370 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DF378u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802DE024; return;
            }
            0x802DF378 => {
                cyc += 7;
                n.r[3] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[17] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[6] = ((n.r[2] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[4] = ((n.r[24] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) < 0;
                n.r[6] = n.r[15];
                if b_taken {
                    cur_pc = 0x802DF39C;
                } else {
                    cur_pc = 0x802DF394;
                }
            }
            0x802DF394 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[4];
                if b_taken {
                    cur_pc = 0x802DF3A0;
                } else {
                    cur_pc = 0x802DF39C;
                }
            }
            0x802DF39C => {
                cyc += 2;
                n.r[2] = 0x3E8u64;
                cur_pc = 0x802DF3A0;
            }
            0x802DF3A0 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DF3B0u64;
                n.r[7] = n.r[2];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x802DF3B0 => {
                cyc += 3;
                n.r[17] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    n.r[4] = n.r[17];
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DF370; return; }
                    cur_pc = 0x802DF370;
                } else {
                    n.cycles = cyc; n.pc = 0x802DF3BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df3bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF3BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF3C4;
                }
            }
            0x802DF3C4 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[18] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[18] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[18] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.w32((n.r[18] as u32).wrapping_add(0x80), n.r[25] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[18] as u32).wrapping_add(0x84), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF45C; return;
                } else {
                    cur_pc = 0x802DF3E0;
                }
            }
            0x802DF3E0 => {
                cyc += 7;
                n.r[16] = n.r8((n.r[18] as u32).wrapping_add(0x3C)) as u64;
                n.r[14] = n.r32((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[18] as u32).wrapping_add(0x3D)) as u64;
                n.r[25] = ((n.r[16] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[15] as u32).wrapping_add(0x8), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF45C; return;
                } else {
                    cur_pc = 0x802DF3FC;
                }
            }
            0x802DF3FC => {
                cyc += 5;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = 0x1E8u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                let b_taken = n.r[5] == 0u64;
                n.w32((n.r[18] as u32).wrapping_add(0x18), n.r[5] as u32);
                if b_taken {
                    cur_pc = 0x802DF42C;
                } else {
                    cur_pc = 0x802DF410;
                }
            }
            0x802DF410 => {
                cyc += 7;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x1EA8));
                n.fpu_lwc1(10, (n.r[5] as u32).wrapping_add(0x14));
                n.fpu_s(2, 8, 6, 10);
                n.fpu_s(13, 4, 8, 0);
                n.r[24] = n.fpu_mfc1(4);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[18] as u32).wrapping_add(0x24), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x802DF430;
                } else {
                    cur_pc = 0x802DF42C;
                }
            }
            0x802DF42C => {
                cyc += 2;
                n.w32((n.r[18] as u32).wrapping_add(0x24), n.r[15] as u32);
                cur_pc = 0x802DF430;
            }
            0x802DF430 => {
                cyc += 3;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.r[4] = n.r[21];
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF43C;
                }
            }
            0x802DF43C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DF444u64;
                n.r[4] = n.r[18];
                n.cycles = cyc; n.pc = 0x802DDF44; return;
            }
            0x802DF444 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = n.r[21];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF460; return;
                } else {
                    cur_pc = 0x802DF44C;
                }
            }
            0x802DF44C => {
                cyc += 4;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[4] = n.r[18];
                n.r[31] = 0xFFFFFFFF802DF45Cu64;
                n.w32((n.r[18] as u32).wrapping_add(0x20), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802DDF44; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df45c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF45C => {
                cyc += 2;
                n.r[4] = n.r[21];
                cur_pc = 0x802DF460;
            }
            0x802DF460 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DF468u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6DB0; return;
            }
            0x802DF468 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.w32((n.r[18] as u32).wrapping_add(0x28), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DEECC; return;
                } else {
                    cur_pc = 0x802DF470;
                }
            }
            0x802DF470 => {
                cyc += 16;
                n.r[14] = n.r32((n.r[18] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[18] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[30] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DF4B0 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.r[16] = n.r32((n.r[4] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[18] = n.r[5];
                n.r[21] = n.r[4];
                let b_taken = n.r[16] == 0u64;
                n.r[23] = 0x17u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF588; return;
                } else {
                    cur_pc = 0x802DF4EC;
                }
            }
            0x802DF4EC => {
                cyc += 2;
                n.r[22] = 0x16u64;
                cur_pc = 0x802DF4F0;
            }
            0x802DF4F0 => {
                cyc += 4;
                n.r[19] = n.r16((n.r[16] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[17] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                let b_taken = n.r[19] == n.r[22];
                if b_taken {
                    n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DF50C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DF500; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df500(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF500 => {
                cyc += 2;
                let b_taken = n.r[19] != n.r[23];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF580; return;
                } else {
                    cur_pc = 0x802DF508;
                }
            }
            0x802DF508 => {
                cyc += 2;
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802DF50C;
            }
            0x802DF50C => {
                cyc += 2;
                let b_taken = n.r[18] != n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF580; return;
                } else {
                    cur_pc = 0x802DF514;
                }
            }
            0x802DF514 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[21] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[16] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[20] = ((n.r[21] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DF528u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DF528 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DF530u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6EB0; return;
            }
            0x802DF530 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                n.r[4] = n.r[16];
                if b_taken {
                    cur_pc = 0x802DF548;
                } else {
                    cur_pc = 0x802DF538;
                }
            }
            0x802DF538 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[17] as u32).wrapping_add(0x8), n.r[8] as u32);
                cur_pc = 0x802DF548;
            }
            0x802DF548 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802DF550u64;
                n.r[5] = n.r[20];
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x802DF550 => {
                cyc += 2;
                let b_taken = n.r[19] != n.r[22];
                if b_taken {
                    n.r[11] = n.r8((n.r[18] as u32).wrapping_add(0x37)) as u64;
                    n.cycles = cyc; n.pc = 0x802DF56C; return;
                } else {
                    cur_pc = 0x802DF558;
                }
            }
            0x802DF558 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[18] as u32).wrapping_add(0x37)) as u64;
                n.r[10] = n.r[9] & 0xFEu64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[18] as u32).wrapping_add(0x37), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF574; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DF568; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df568(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF568 => {
                cyc += 2;
                n.r[11] = n.r8((n.r[18] as u32).wrapping_add(0x37)) as u64;
                cur_pc = 0x802DF56C;
            }
            0x802DF56C => {
                cyc += 3;
                n.r[12] = n.r[11] & 0xFDu64;
                n.w8((n.r[18] as u32).wrapping_add(0x37), n.r[12] as u8);
                cur_pc = 0x802DF574;
            }
            0x802DF574 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[18] as u32).wrapping_add(0x37)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                    cur_pc = 0x802DF58C;
                } else {
                    cur_pc = 0x802DF580;
                }
            }
            0x802DF580 => {
                cyc += 2;
                let b_taken = n.r[17] != 0u64;
                n.r[16] = n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF4F0; return;
                } else {
                    cur_pc = 0x802DF588;
                }
            }
            0x802DF588 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                cur_pc = 0x802DF58C;
            }
            0x802DF58C => {
                cyc += 10;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DF5B4 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[14] = n.r8((n.r[4] as u32).wrapping_add(0x34)) as u64;
                n.r[17] = n.r[4];
                n.r[16] = 0u64;
                let b_taken = (n.r[14] as i64) <= 0;
                n.r[18] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF60C; return;
                } else {
                    cur_pc = 0x802DF5DC;
                }
            }
            0x802DF5DC => {
                cyc += 2;
                n.r[15] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                cur_pc = 0x802DF5E0;
            }
            0x802DF5E0 => {
                cyc += 5;
                n.r[4] = n.r[17];
                n.r[5] = n.r[16];
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DF5F4u64;
                n.w32(n.r[24] as u32, 0u32);
                n.cycles = cyc; n.pc = 0x802DDEC4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df5f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF5F4 => {
                cyc += 6;
                n.r[25] = n.r8((n.r[17] as u32).wrapping_add(0x34)) as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[15] = n.r32((n.r[17] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DF5E0; return;
                } else {
                    cur_pc = 0x802DF60C;
                }
            }
            0x802DF60C => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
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

pub fn f_802df624(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF624 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[16] as u32);
                n.r[6] = n.r32((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x18), 0u32);
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                n.r[15] = 0xFFu64;
                n.r[24] = 0x1E8u64;
                n.r[25] = 0x7FFFu64;
                n.w16((n.r[4] as u32).wrapping_add(0x30), n.r[15] as u16);
                n.w32((n.r[4] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x2C), 0u32);
                n.w16((n.r[4] as u32).wrapping_add(0x32), n.r[25] as u16);
                n.w32((n.r[4] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[8] = n.r8((n.r[5] as u32).wrapping_add(0x9)) as u64;
                n.r[9] = 0x3E80u64;
                n.w32((n.r[4] as u32).wrapping_add(0x5C), n.r[9] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x1C), 0u32);
                n.w8((n.r[4] as u32).wrapping_add(0x35), n.r[8] as u8);
                n.r[10] = n.r32((n.r[5] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = 0x9u64;
                n.r[17] = n.r[5];
                n.w32((n.r[4] as u32).wrapping_add(0x70), n.r[10] as u32);
                n.r[11] = n.r32((n.r[5] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[16] = n.r[4];
                n.r[15] = 0x10u64;
                n.w32((n.r[4] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.r[12] = n.r32((n.r[5] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DF6A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df6a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF6A4 => {
                cyc += 13;
                n.w32((n.r[4] as u32).wrapping_add(0x7C), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x80), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x84), 0u32);
                n.w16((n.r[4] as u32).wrapping_add(0x38), n.r[13] as u16);
                n.w32((n.r[4] as u32).wrapping_add(0x78), n.r[12] as u32);
                n.r[14] = n.r8((n.r[5] as u32).wrapping_add(0x8)) as u64;
                n.r[5] = 0u64;
                n.w8((n.r[4] as u32).wrapping_add(0x34), n.r[14] as u8);
                n.r[7] = n.r8((n.r[17] as u32).wrapping_add(0x8)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF802DF6D8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[6] as u32);
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DF6D8 => {
                cyc += 3;
                n.w32((n.r[16] as u32).wrapping_add(0x60), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF802DF6E4u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DF5B4; return;
            }
            0x802DF6E4 => {
                cyc += 7;
                n.r[7] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[24] = 0x38u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DF700u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DF700 => {
                cyc += 6;
                n.w32((n.r[16] as u32).wrapping_add(0x6C), 0u32);
                n.r[25] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                let b_taken = (n.r[25] as i64) <= 0;
                n.r[10] = 0x1Cu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF740; return;
                } else {
                    cur_pc = 0x802DF718;
                }
            }
            0x802DF718 => {
                cyc += 3;
                n.r[3] = n.r[2];
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                cur_pc = 0x802DF720;
            }
            0x802DF720 => {
                cyc += 8;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[8] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x6C), n.r[3] as u32);
                n.r[9] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DF720; return; }
                    cur_pc = 0x802DF720;
                } else {
                    n.cycles = cyc; n.pc = 0x802DF740; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df740(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF740 => {
                cyc += 7;
                n.w32((n.r[16] as u32).wrapping_add(0x64), 0u32);
                n.w32((n.r[16] as u32).wrapping_add(0x68), 0u32);
                n.r[7] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DF75Cu64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DF75C => {
                cyc += 4;
                n.r[4] = ((n.r[16] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = n.r[2];
                n.r[31] = 0xFFFFFFFF802DF76Cu64;
                n.r[6] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6E3C; return;
            }
            0x802DF76C => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF802E0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFEE8C)) as i32 as i64 as u64;
                n.w32(n.r[16] as u32, 0u32);
                n.w32((n.r[16] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x4), n.r[16] as u32);
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DF790u64;
                n.r[5] = n.r[16];
                n.cycles = cyc; n.pc = 0x802D6F70; return;
            }
            0x802DF790 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DF7B0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                n.r[14] = n.r32((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802DF888; return;
                } else {
                    cur_pc = 0x802DF7D0;
                }
            }
            0x802DF7D0 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DF7DCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802D9D30; return;
            }
            0x802DF7DC => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[6] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF884; return;
                } else {
                    cur_pc = 0x802DF7EC;
                }
            }
            0x802DF7EC => {
                cyc += 3;
                n.r[3] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                n.r[2] = n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF804; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DF7F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df7f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF7F8 => {
                cyc += 4;
                n.r[3] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r[3] & 0xFFu64;
                n.r[3] = n.r[15];
                cur_pc = 0x802DF804;
            }
            0x802DF804 => {
                cyc += 21;
                n.r[25] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = 0xDu64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, 0u32);
                n.w16((n.r[6] as u32).wrapping_add(0x8), n.r[10] as u16);
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r16((n.r[7] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.w16((n.r[6] as u32).wrapping_add(0xA), n.r[11] as u16);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.w8((n.r[6] as u32).wrapping_add(0x12), n.r[12] as u8);
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.w8((n.r[6] as u32).wrapping_add(0x13), n.r[3] as u8);
                n.w16((n.r[6] as u32).wrapping_add(0x10), n.r[13] as u16);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_swc1(4, (n.r[6] as u32).wrapping_add(0xC));
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF802DF858u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D9C28; return;
            }
            0x802DF858 => {
                cyc += 11;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.w32((n.r[6] as u32).wrapping_add(0x14), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[15] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DF884u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DF884 => {
                cyc += 2;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                cur_pc = 0x802DF888;
            }
            0x802DF888 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df8a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF8A0 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.r[17] = 0xFFFFFFFF80300000u64;
                n.r[14] = 0xFFFFFFFFA4400000u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802DF8DCu64;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802DF8DC => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[18] = n.r[2];
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[16] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                n.r[12] = n.r16(n.r[17] as u32) as u64;
                n.r[13] = n.r[12] & 0x2u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802DF92C;
                } else {
                    cur_pc = 0x802DF910;
                }
            }
            0x802DF910 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFF000u64;
                n.r[24] = n.r[15] & n.r[1];
                n.r[25] = n.r[14] | n.r[24];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[17] as u32).wrapping_add(0x20), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802DF934;
                } else {
                    cur_pc = 0x802DF92C;
                }
            }
            0x802DF92C => {
                cyc += 3;
                n.r[8] = n.r32((n.r[16] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[17] as u32).wrapping_add(0x20), n.r[8] as u32);
                cur_pc = 0x802DF934;
            }
            0x802DF934 => {
                cyc += 4;
                n.r[9] = n.r16(n.r[17] as u32) as u64;
                n.r[10] = n.r[9] & 0x4u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DFA44; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DF944; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df944(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF944 => {
                cyc += 12;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[16] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = n.r[15] & 0xFFFu64;
                n.fpu_mtc1(6, n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                n.fpu_lwc1(4, (n.r[17] as u32).wrapping_add(0x24));
                let b_taken = (n.r[14] as i64) >= 0;
                n.fpu_w(32, 8, 6);
                if b_taken {
                    cur_pc = 0x802DF984;
                } else {
                    cur_pc = 0x802DF974;
                }
            }
            0x802DF974 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 8, 8, 10);
                cur_pc = 0x802DF984;
            }
            0x802DF984 => {
                cyc += 12;
                n.fpu_s(2, 16, 4, 8);
                n.r[25] = 0x1u64;
                n.r[24] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[25] as u32);
                n.fpu_s(36, 18, 16, 0);
                n.r[25] = n.fpu_cfc1(31);
                n.r[1] = n.r[25] & 0x4u64;
                n.r[25] = n.r[25] & 0x78u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF9FC; return;
                } else {
                    cur_pc = 0x802DF9B4;
                }
            }
            0x802DF9B4 => {
                cyc += 12;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[25] = 0x1u64;
                n.fpu_s(1, 18, 16, 18);
                n.fpu_ctc1(31, n.r[25] as u32);
                n.fpu_s(36, 18, 18, 0);
                n.r[25] = n.fpu_cfc1(31);
                n.r[1] = n.r[25] & 0x4u64;
                n.r[25] = n.r[25] & 0x78u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DF9F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802DF9E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802df9e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DF9E4 => {
                cyc += 4;
                n.r[25] = n.fpu_mfc1(18);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[25] = n.r[25] | n.r[1];
                if b_taken {
                    cur_pc = 0x802DFA0C;
                } else {
                    cur_pc = 0x802DF9F4;
                }
            }
            0x802DF9F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802DFA0C;
                } else {
                    cur_pc = 0x802DF9FC;
                }
            }
            0x802DF9FC => {
                cyc += 4;
                n.r[25] = n.fpu_mfc1(18);
                let b_taken = (n.r[25] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DF9F4; return; }
                    cur_pc = 0x802DF9F4;
                } else {
                    cur_pc = 0x802DFA0C;
                }
            }
            0x802DFA0C => {
                cyc += 14;
                n.w32((n.r[17] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[17] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFF000u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[16] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[24] as u32);
                n.r[13] = n.r[12] & n.r[1];
                n.r[15] = n.r[8] | n.r[13];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[17] as u32).wrapping_add(0x2C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802DFA60;
                } else {
                    cur_pc = 0x802DFA44;
                }
            }
            0x802DFA44 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[16] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[17] as u32).wrapping_add(0x2C), n.r[9] as u32);
                cur_pc = 0x802DFA60;
            }
            0x802DFA60 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[16] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[10] as u32);
                n.r[11] = n.r16(n.r[17] as u32) as u64;
                n.r[12] = n.r[11] & 0x20u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DFA7C; return;
                } else {
                    cur_pc = 0x802DFA78;
                }
            }
            0x802DFA78 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.cycles = cyc; n.pc = 0x802DFA7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dfa7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DFA7C => {
                cyc += 4;
                n.r[8] = n.r16(n.r[17] as u32) as u64;
                n.r[13] = n.r[8] & 0x40u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802DFA9C;
                } else {
                    cur_pc = 0x802DFA8C;
                }
            }
            0x802DFA8C => {
                cyc += 3;
                n.w32((n.r[17] as u32).wrapping_add(0x2C), 0u32);
                n.r[31] = 0xFFFFFFFF802DFA98u64;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802DFA98 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[2] as u32);
                cur_pc = 0x802DFA9C;
            }
            0x802DFA9C => {
                cyc += 4;
                n.r[15] = n.r16(n.r[17] as u32) as u64;
                n.r[14] = n.r[15] & 0x80u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802DFACC; return;
                } else {
                    cur_pc = 0x802DFAAC;
                }
            }
            0x802DFAAC => {
                cyc += 7;
                n.r[24] = n.r16((n.r[17] as u32).wrapping_add(0x28)) as u64;
                n.r[1] = 0x3FF0000u64;
                n.r[4] = n.r32((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = n.r[25] & n.r[1];
                n.r[31] = 0xFFFFFFFF802DFAC8u64;
                n.w32((n.r[17] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802DFAC8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x802DFACC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dfacc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DFACC => {
                cyc += 32;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFA4400000u64;
                n.r[8] = 0xFFFFFFFFA4400000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFA4400000u64;
                n.r[24] = 0xFFFFFFFFA4400000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[12] as u32);
                n.r[13] = n.r32((n.r[16] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFA4400000u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[14] = n.r32((n.r[16] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[25] = n.r32((n.r[16] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.r[10] = n.r32((n.r[16] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFA4400000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[16] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802DFB48;
            }
            0x802DFB48 => {
                cyc += 2;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DFB4C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dfb4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DFB4C => {
                cyc += 30;
                n.r[11] = ((n.r[16] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFA4400000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFA4400000u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[16] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFA4400000u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), n.r[24] as u32);
                n.r[9] = n.r32((n.r[17] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[11] = n.r32((n.r[17] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.r[8] = n.r32((n.r[17] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[8] as u32);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6E30)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6E34), n.r[15] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6E30), n.r[17] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6E30)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6E34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                cur_pc = 0x802DFBC0;
            }
            0x802DFBC0 => {
                cyc += 3;
                n.r[1] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802DFBC8;
            }
            0x802DFBC8 => {
                cyc += 2;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802DFBCC;
            }
            0x802DFBCC => {
                cyc += 6;
                n.w32((n.r[14] as u32).wrapping_sub(0xC), n.r[1] as u32);
                n.r[1] = n.r32((n.r[24] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_sub(0x8), n.r[1] as u32);
                n.r[1] = n.r32((n.r[24] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[10];
                n.w32((n.r[14] as u32).wrapping_sub(0x4), n.r[1] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DFBC0; return; }
                    cur_pc = 0x802DFBC0;
                } else {
                    n.cycles = cyc; n.pc = 0x802DFBE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dfbe4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DFBE4 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DFC00 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFFA4500000u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                cur_pc = 0x802DFC0C;
            }
            0x802DFC0C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = n.r[4] & n.r[1];
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802DFC24;
                } else {
                    cur_pc = 0x802DFC1C;
                }
            }
            0x802DFC1C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802DFC28;
                } else {
                    cur_pc = 0x802DFC24;
                }
            }
            0x802DFC24 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802DFC28;
            }
            0x802DFC28 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DFC30 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[5] = 0xFFFFFFFF802E0000u64;
                n.r[6] = 0xFFFFFFFF802E0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x20E0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x2114)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DFC54u64;
                n.r[7] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802E45C0; return;
            }
            0x802DFC54 => {
                cyc += 8;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[4] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[4] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dfc74(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DFC74 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[6] = 0xFFFFFFFF802E0000u64;
                n.r[5] = 0xFFFFFFFF802E0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x480)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x450)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DFCA0u64;
                n.r[7] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802E45C0; return;
            }
            0x802DFCA0 => {
                cyc += 10;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x14), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DFCC8 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[6] = 0xFFFFFFFF802E0000u64;
                n.r[5] = 0xFFFFFFFF802E0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x2000)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1FD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DFCF4u64;
                n.r[7] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802E45C0; return;
            }
            0x802DFCF4 => {
                cyc += 10;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x14), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dfd1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DFD1C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[5] = 0xFFFFFFFF802E0000u64;
                n.r[6] = 0xFFFFFFFF802E0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x10F0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x11DC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DFD44u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802E45C0; return;
            }
            0x802DFD44 => {
                cyc += 7;
                n.r[14] = 0x20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DFD60u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DFD60 => {
                cyc += 17;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[15] = 0x1u64;
                n.w32((n.r[8] as u32).wrapping_add(0x14), n.r[2] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[8] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[8] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[8] as u32).wrapping_add(0x2C), 0u32);
                n.fpu_swc1(4, (n.r[8] as u32).wrapping_add(0x20));
                n.fpu_swc1(6, (n.r[8] as u32).wrapping_add(0x18));
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dfda4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DFDA4 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.r[6] = 0xFFFFFFFF802E0000u64;
                n.r[5] = 0xFFFFFFFF802E0000u64;
                n.r[16] = n.r[4];
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC4C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x5A0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DFDD4u64;
                n.r[7] = 0u64;
                n.cycles = cyc; n.pc = 0x802E45C0; return;
            }
            0x802DFDD4 => {
                cyc += 7;
                n.r[14] = 0x20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DFDF0u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DFDF0 => {
                cyc += 8;
                n.w32((n.r[16] as u32).wrapping_add(0x14), n.r[2] as u32);
                n.r[15] = 0x20u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DFE10u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DFE10 => {
                cyc += 5;
                n.w32((n.r[16] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[16] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802DFE24u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802DFE24 => {
                cyc += 10;
                n.r[24] = 0x1u64;
                n.w32((n.r[16] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[16] as u32).wrapping_add(0x40), n.r[24] as u32);
                n.w32((n.r[16] as u32).wrapping_add(0x44), 0u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dfe4c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DFE4C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[5] = 0xFFFFFFFF802E0000u64;
                n.r[6] = 0xFFFFFFFF802E0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1504)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x194C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802DFE74u64;
                n.r[7] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802E45C0; return;
            }
            0x802DFE74 => {
                cyc += 7;
                n.r[14] = 0x50u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802DFE90u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802DFE90 => {
                cyc += 24;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[3] = 0x1u64;
                n.w32((n.r[8] as u32).wrapping_add(0x14), n.r[2] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x48), 0u32);
                n.w16((n.r[8] as u32).wrapping_add(0x1A), n.r[3] as u16);
                n.w16((n.r[8] as u32).wrapping_add(0x28), n.r[3] as u16);
                n.w16((n.r[8] as u32).wrapping_add(0x2E), n.r[3] as u16);
                n.w16((n.r[8] as u32).wrapping_add(0x1C), n.r[3] as u16);
                n.w16((n.r[8] as u32).wrapping_add(0x1E), n.r[3] as u16);
                n.w16((n.r[8] as u32).wrapping_add(0x20), 0u64 as u16);
                n.w16((n.r[8] as u32).wrapping_add(0x22), 0u64 as u16);
                n.w16((n.r[8] as u32).wrapping_add(0x26), n.r[3] as u16);
                n.w16((n.r[8] as u32).wrapping_add(0x24), 0u64 as u16);
                n.w32((n.r[8] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[8] as u32).wrapping_add(0x34), 0u32);
                n.w16((n.r[8] as u32).wrapping_add(0x18), 0u64 as u16);
                n.w32((n.r[8] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[8] as u32).wrapping_add(0x40), 0u32);
                n.w32((n.r[8] as u32).wrapping_add(0x44), 0u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dfef0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DFEF0 => {
                cyc += 13;
                n.r[2] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[25] = 0x4000u64;
                n.r[9] = 0x1u64;
                n.r[14] = ((n.r[2] as u32) << 14) as i32 as i64 as u64;
                n.r[3] = ((n.r[14] as i32) >> 15) as i64 as u64;
                n.r[15] = ((n.r[3] as u32) << 16) as i32 as i64 as u64;
                n.r[3] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x2), n.r[8] as u16);
                n.w32((n.r[4] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[5] = 0u64;
                n.r[6] = n.r[4];
                cur_pc = 0x802DFF20;
            }
            0x802DFF20 => {
                cyc += 5;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (8i64) { 1 } else { 0 };
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[6] as u32).wrapping_add(0x6), 0u64 as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DFF20; return; }
                    cur_pc = 0x802DFF20;
                } else {
                    cur_pc = 0x802DFF34;
                }
            }
            0x802DFF34 => {
                cyc += 12;
                n.fpu_mtc1(4, n.r[3] as u32);
                n.r[1] = 0x40D00000u64;
                n.fpu_mtc1(13, n.r[1] as u32);
                n.fpu_w(33, 6, 4);
                n.fpu_mtc1(12, 0u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (16i64) { 1 } else { 0 };
                n.w16((n.r[6] as u32).wrapping_add(0x8), n.r[3] as u16);
                n.fpu_d(3, 2, 6, 12);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = n.r[1] == 0u64;
                n.fpu_d(6, 0, 2, 0);
                if b_taken {
                    cur_pc = 0x802DFF88;
                } else {
                    cur_pc = 0x802DFF64;
                }
            }
            0x802DFF64 => {
                cyc += 9;
                n.fpu_d(2, 0, 0, 2);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (16i64) { 1 } else { 0 };
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.fpu_d(2, 8, 0, 12);
                n.fpu_d(13, 10, 8, 0);
                n.r[11] = n.fpu_mfc1(10);
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[6] as u32).wrapping_add(0x6), n.r[11] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802DFF64; return; }
                    cur_pc = 0x802DFF64;
                } else {
                    cur_pc = 0x802DFF88;
                }
            }
            0x802DFF88 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802dff90(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802DFF90 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[22] as u32);
                n.r[22] = n.r[6];
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[16] as u32);
                n.r[16] = n.r[5];
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[21] as u32);
                n.r[6] = 0xFFFFFFFF802E0000u64;
                n.r[21] = n.r[4];
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[30] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[17] as u32);
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4E90)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802DFFECu64;
                n.r[7] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802E45C0; return;
            }
            0x802DFFEC => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF802E0000u64;
                n.r[15] = 0xFFFFFFFF802E0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4EA8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4C78)) as i32 as i64 as u64;
                n.w32((n.r[21] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.w32((n.r[21] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.r[24] = n.r8((n.r[16] as u32).wrapping_add(0x1C)) as u64;
                n.r[19] = 0xFFFFFFFF80300000u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x79F8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0x6u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E0078; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E0020; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

