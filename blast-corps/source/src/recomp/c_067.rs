// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8026D05C {
            if v_pc < 0x8026C874 {
                if v_pc < 0x8026C460 {
                    if v_pc < 0x8026C1DC {
                        if v_pc >= 0x8026C010 && v_pc <= 0x8026C094 { f_8026c010(n); }
                        else                         if v_pc >= 0x8026C0B0 && v_pc <= 0x8026C12C { f_8026c0b0(n); }
                        else                         if v_pc >= 0x8026C134 && v_pc <= 0x8026C1C8 { f_8026c134(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026C1DC && v_pc <= 0x8026C26C { f_8026c1dc(n); }
                        else                         if v_pc >= 0x8026C278 && v_pc <= 0x8026C2F0 { f_8026c278(n); }
                        else                         if v_pc >= 0x8026C31C && v_pc <= 0x8026C388 { f_8026c31c(n); }
                        else                         if v_pc >= 0x8026C3C0 && v_pc <= 0x8026C454 { f_8026c3c0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026C63C {
                        if v_pc >= 0x8026C460 && v_pc <= 0x8026C4DC { f_8026c460(n); }
                        else                         if v_pc >= 0x8026C4F0 && v_pc <= 0x8026C590 { f_8026c4f0(n); }
                        else                         if v_pc >= 0x8026C59C && v_pc <= 0x8026C630 { f_8026c59c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026C63C && v_pc <= 0x8026C6C0 { f_8026c63c(n); }
                        else                         if v_pc >= 0x8026C6D4 && v_pc <= 0x8026C754 { f_8026c6d4(n); }
                        else                         if v_pc >= 0x8026C75C && v_pc <= 0x8026C7C0 { f_8026c75c(n); }
                        else                         if v_pc >= 0x8026C7D4 && v_pc <= 0x8026C844 { f_8026c7d4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8026CC84 {
                    if v_pc < 0x8026CA34 {
                        if v_pc >= 0x8026C874 && v_pc <= 0x8026C8FC { f_8026c874(n); }
                        else                         if v_pc >= 0x8026C910 && v_pc <= 0x8026C994 { f_8026c910(n); }
                        else                         if v_pc >= 0x8026C99C && v_pc <= 0x8026CA18 { f_8026c99c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026CA34 && v_pc <= 0x8026CAB4 { f_8026ca34(n); }
                        else                         if v_pc >= 0x8026CAC8 && v_pc <= 0x8026CB38 { f_8026cac8(n); }
                        else                         if v_pc >= 0x8026CB5C && v_pc <= 0x8026CBE8 { f_8026cb5c(n); }
                        else                         if v_pc >= 0x8026CC00 && v_pc <= 0x8026CC4C { f_8026cc00(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026CDF4 {
                        if v_pc >= 0x8026CC84 && v_pc <= 0x8026CCF0 { f_8026cc84(n); }
                        else                         if v_pc >= 0x8026CD04 && v_pc <= 0x8026CD74 { f_8026cd04(n); }
                        else                         if v_pc >= 0x8026CD88 && v_pc <= 0x8026CDEC { f_8026cd88(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026CDF4 && v_pc <= 0x8026CE74 { f_8026cdf4(n); }
                        else                         if v_pc >= 0x8026CE88 && v_pc <= 0x8026CED4 { f_8026ce88(n); }
                        else                         if v_pc >= 0x8026CF38 && v_pc <= 0x8026CF8C { f_8026cf38(n); }
                        else                         if v_pc >= 0x8026CFC4 && v_pc <= 0x8026D04C { f_8026cfc4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8026D884 {
                if v_pc < 0x8026D430 {
                    if v_pc < 0x8026D1FC {
                        if v_pc >= 0x8026D05C && v_pc <= 0x8026D0C8 { f_8026d05c(n); }
                        else                         if v_pc >= 0x8026D104 && v_pc <= 0x8026D160 { f_8026d104(n); }
                        else                         if v_pc >= 0x8026D17C && v_pc <= 0x8026D1B4 { f_8026d17c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026D1FC && v_pc <= 0x8026D234 { f_8026d1fc(n); }
                        else                         if v_pc >= 0x8026D27C && v_pc <= 0x8026D2C4 { f_8026d27c(n); }
                        else                         if v_pc >= 0x8026D2F0 && v_pc <= 0x8026D37C { f_8026d2f0(n); }
                        else                         if v_pc >= 0x8026D390 && v_pc <= 0x8026D42C { f_8026d390(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026D5FC {
                        if v_pc >= 0x8026D430 && v_pc <= 0x8026D4B8 { f_8026d430(n); }
                        else                         if v_pc >= 0x8026D4D4 && v_pc <= 0x8026D548 { f_8026d4d4(n); }
                        else                         if v_pc >= 0x8026D55C && v_pc <= 0x8026D5DC { f_8026d55c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026D5FC && v_pc <= 0x8026D690 { f_8026d5fc(n); }
                        else                         if v_pc >= 0x8026D6A0 && v_pc <= 0x8026D6E0 { f_8026d6a0(n); }
                        else                         if v_pc >= 0x8026D74C && v_pc <= 0x8026D7D0 { f_8026d74c(n); }
                        else                         if v_pc >= 0x8026D7E0 && v_pc <= 0x8026D84C { f_8026d7e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8026DC2C {
                    if v_pc < 0x8026DA1C {
                        if v_pc >= 0x8026D884 && v_pc <= 0x8026D90C { f_8026d884(n); }
                        else                         if v_pc >= 0x8026D928 && v_pc <= 0x8026D9AC { f_8026d928(n); }
                        else                         if v_pc >= 0x8026D9BC && v_pc <= 0x8026DA14 { f_8026d9bc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026DA1C && v_pc <= 0x8026DA1C { f_8026da1c(n); }
                        else                         if v_pc >= 0x8026DA94 && v_pc <= 0x8026DB1C { f_8026da94(n); }
                        else                         if v_pc >= 0x8026DB2C && v_pc <= 0x8026DB2C { f_8026db2c(n); }
                        else                         if v_pc >= 0x8026DBAC && v_pc <= 0x8026DC1C { f_8026dbac(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026DE20 {
                        if v_pc >= 0x8026DC2C && v_pc <= 0x8026DC84 { f_8026dc2c(n); }
                        else                         if v_pc >= 0x8026DC8C && v_pc <= 0x8026DC8C { f_8026dc8c(n); }
                        else                         if v_pc >= 0x8026DD08 && v_pc <= 0x8026DD90 { f_8026dd08(n); }
                        else                         if v_pc >= 0x8026DDA0 && v_pc <= 0x8026DDA0 { f_8026dda0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026DE20 && v_pc <= 0x8026DE98 { f_8026de20(n); }
                        else                         if v_pc >= 0x8026DEC8 && v_pc <= 0x8026DF5C { f_8026dec8(n); }
                        else                         if v_pc >= 0x8026DF70 && v_pc <= 0x8026DFE8 { f_8026df70(n); }
                        else                         if v_pc >= 0x8026DFF4 && v_pc <= 0x8026DFF4 { f_8026dff4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8026C010 || nxt > 0x8026DFF4 { return; }
    }
}

pub fn f_8026c010(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C010 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44EC)) as u64;
                n.r[15] = n.r[25] & 0x8000u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C0BC; return;
                } else {
                    cur_pc = 0x8026C024;
                }
            }
            0x8026C024 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E6), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x8026C068;
                } else {
                    cur_pc = 0x8026C044;
                }
            }
            0x8026C044 => {
                cyc += 10;
                n.r[10] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x741C)) as i32 as i64 as u64;
                n.r[1] = 0x8000000u64;
                n.r[14] = n.r[11] & n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x120), n.r[14] as u32);
                cur_pc = 0x8026C068;
            }
            0x8026C068 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x8026C094;
                } else {
                    cur_pc = 0x8026C07C;
                }
            }
            0x8026C07C => {
                cyc += 3;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x124)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8026C094;
                } else {
                    cur_pc = 0x8026C088;
                }
            }
            0x8026C088 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C0B0; return;
                } else {
                    cur_pc = 0x8026C094;
                }
            }
            0x8026C094 => {
                cyc += 7;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x126)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0x1u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E8), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E4), n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C0BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026C0B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c0b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C0B0 => {
                cyc += 4;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x126)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E6), n.r[9] as u16);
                cur_pc = 0x8026C0BC;
            }
            0x8026C0BC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x8026C0D8;
                } else {
                    cur_pc = 0x8026C0D0;
                }
            }
            0x8026C0D0 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                n.w16((n.r[29] as u32).wrapping_add(0x130), n.r[10] as u16);
                cur_pc = 0x8026C0D8;
            }
            0x8026C0D8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44EC), 0u64 as u16);
                cur_pc = 0x8026C0E0;
            }
            0x8026C0E0 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C134; return;
                } else {
                    cur_pc = 0x8026C0F4;
                }
            }
            0x8026C0F4 => {
                cyc += 12;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44E6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E8), n.r[14] as u16);
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E6), n.r[12] as u16);
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026C12C;
                } else {
                    cur_pc = 0x8026C124;
                }
            }
            0x8026C124 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF54; return;
                } else {
                    cur_pc = 0x8026C12C;
                }
            }
            0x8026C12C => {
                cyc += 3;
                n.r[8] = 0x1u64;
                n.w16((n.r[29] as u32).wrapping_add(0x130), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x8026C134; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c134(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C134 => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF8026C160u64;
                n.r[4] = n.r[24];
                n.cycles = cyc; n.pc = 0x8026FB50; return;
            }
            0x8026C160 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r[11] & 0x20u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C340; return;
                } else {
                    cur_pc = 0x8026C174;
                }
            }
            0x8026C174 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C340; return;
                } else {
                    cur_pc = 0x8026C188;
                }
            }
            0x8026C188 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC28)) as u64;
                n.r[8] = n.r[13] & 0x8000u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8026C1B0;
                } else {
                    cur_pc = 0x8026C19C;
                }
            }
            0x8026C19C => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0xC2A)) as u64;
                n.r[15] = n.r[25] & 0x8000u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C1F0; return;
                } else {
                    cur_pc = 0x8026C1B0;
                }
            }
            0x8026C1B0 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[24] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r[24] & n.r[1];
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C290; return;
                } else {
                    cur_pc = 0x8026C1C8;
                }
            }
            0x8026C1C8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xC28)) as u64;
                n.r[14] = n.r[11] & 0x1000u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C290; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026C1DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c1dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C1DC => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0xC2A)) as u64;
                n.r[13] = n.r[12] & 0x1000u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C290; return;
                } else {
                    cur_pc = 0x8026C1F0;
                }
            }
            0x8026C1F0 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[8] as u32).wrapping_add(0x1A)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C290; return;
                } else {
                    cur_pc = 0x8026C200;
                }
            }
            0x8026C200 => {
                cyc += 10;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x16)) as u64;
                let b_taken = n.r[11] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x13A), n.r[11] as u16);
                if b_taken {
                    cur_pc = 0x8026C23C;
                } else {
                    cur_pc = 0x8026C228;
                }
            }
            0x8026C228 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[11];
                n.r[31] = 0xFFFFFFFF8026C23Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026C23C => {
                cyc += 12;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x18)) as u64;
                n.r[25] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[8] as u32) as u64;
                n.r[15] = n.r[9] & 0x10u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C278; return;
                } else {
                    cur_pc = 0x8026C26C;
                }
            }
            0x8026C26C => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), n.r[24] as u8);
                n.cycles = cyc; n.pc = 0x8026C278; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c278(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C278 => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0x1u64;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x18)) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x130), n.r[12] as u16);
                n.w16((n.r[1] as u32).wrapping_sub(0x44EA), n.r[11] as u16);
                cur_pc = 0x8026C290;
            }
            0x8026C290 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC28)) as u64;
                n.r[14] = n.r[13] & 0x4000u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C340; return;
                } else {
                    cur_pc = 0x8026C2A4;
                }
            }
            0x8026C2A4 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0xC2A)) as u64;
                n.r[8] = n.r[25] & 0x4000u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C340; return;
                } else {
                    cur_pc = 0x8026C2B8;
                }
            }
            0x8026C2B8 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0x20000000u64;
                n.r[15] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & n.r[1];
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C32C; return;
                } else {
                    cur_pc = 0x8026C2D0;
                }
            }
            0x8026C2D0 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x1A)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C32C; return;
                } else {
                    cur_pc = 0x8026C2DC;
                }
            }
            0x8026C2DC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDEu64;
                n.r[31] = 0xFFFFFFFF8026C2F0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026C2F0 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0x1u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44EA), n.r[11] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x130), n.r[12] as u16);
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.r[25] = n.r[14] & n.r[1];
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C340; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026C31C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c31c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C31C => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x8026C340;
                } else {
                    cur_pc = 0x8026C32C;
                }
            }
            0x8026C32C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xD0u64;
                n.r[31] = 0xFFFFFFFF8026C340u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026C340 => {
                cyc += 3;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x130)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C91C; return;
                } else {
                    cur_pc = 0x8026C34C;
                }
            }
            0x8026C34C => {
                cyc += 9;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[17] = 0xFFFFFFFF80370000u64;
                n.r[17] = n.r16((n.r[17] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4504), n.r[24] as u32);
                n.r[1] = 0x1u64;
                let b_taken = n.r[17] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C460; return;
                } else {
                    cur_pc = 0x8026C370;
                }
            }
            0x8026C370 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C8A8; return;
                } else {
                    cur_pc = 0x8026C378;
                }
            }
            0x8026C378 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C7D4; return;
                } else {
                    cur_pc = 0x8026C380;
                }
            }
            0x8026C380 => {
                cyc += 2;
                let b_taken = n.r[17] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C91C; return;
                } else {
                    cur_pc = 0x8026C388;
                }
            }
            0x8026C388 => {
                cyc += 14;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x44F8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 6, 8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_s(2, 18, 10, 16);
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[1] = 0x4F800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C3CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026C3C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c3c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C3C0 => {
                cyc += 4;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 6, 6, 8);
                cur_pc = 0x8026C3CC;
            }
            0x8026C3CC => {
                cyc += 12;
                n.fpu_s(1, 10, 6, 18);
                n.r[11] = 0x1u64;
                n.r[10] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_s(36, 16, 10, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    cur_pc = 0x8026C444;
                } else {
                    cur_pc = 0x8026C3FC;
                }
            }
            0x8026C3FC => {
                cyc += 12;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[11] = 0x1u64;
                n.fpu_s(1, 16, 10, 16);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_s(36, 16, 16, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x8026C43C;
                } else {
                    cur_pc = 0x8026C42C;
                }
            }
            0x8026C42C => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(16);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = n.r[11] | n.r[1];
                if b_taken {
                    cur_pc = 0x8026C454;
                } else {
                    cur_pc = 0x8026C43C;
                }
            }
            0x8026C43C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x8026C454;
                } else {
                    cur_pc = 0x8026C444;
                }
            }
            0x8026C444 => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(16);
                let b_taken = (n.r[11] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026C43C; return; }
                    cur_pc = 0x8026C43C;
                } else {
                    cur_pc = 0x8026C454;
                }
            }
            0x8026C454 => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4504), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8026C460; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c460(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C460 => {
                cyc += 12;
                n.r[12] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E4), n.r[12] as u16);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r[14] & 0x18u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x42200000u64;
                if b_taken {
                    cur_pc = 0x8026C4A0;
                } else {
                    cur_pc = 0x8026C490;
                }
            }
            0x8026C490 => {
                cyc += 4;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x44F8));
                if b_taken {
                    cur_pc = 0x8026C4B0;
                } else {
                    cur_pc = 0x8026C4A0;
                }
            }
            0x8026C4A0 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x408C));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x44F8));
                cur_pc = 0x8026C4B0;
            }
            0x8026C4B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026C4B8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026EF70; return;
            }
            0x8026C4B8 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[8] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[15] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x13A), n.r[15] as u16);
                if b_taken {
                    cur_pc = 0x8026C4DC;
                } else {
                    cur_pc = 0x8026C4C8;
                }
            }
            0x8026C4C8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[15];
                n.r[31] = 0xFFFFFFFF8026C4DCu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026C4DC => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x400u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C59C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026C4F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c4f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C4F0 => {
                cyc += 12;
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[11] as u16);
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[14] as u32) as u64;
                n.r[8] = n.r[25] & 0x1u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x8026C590;
                } else {
                    cur_pc = 0x8026C520;
                }
            }
            0x8026C520 => {
                cyc += 6;
                n.r[15] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as u64;
                n.r[9] = n.r16((n.r[24] as u32).wrapping_add(0x10)) as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026C590;
                } else {
                    cur_pc = 0x8026C538;
                }
            }
            0x8026C538 => {
                cyc += 14;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = n.r[13] & 0xFFFFu64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[13] as u16);
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[24] as u32) as u64;
                n.r[9] = n.r[15] & 0x1u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x8026C590;
                } else {
                    cur_pc = 0x8026C570;
                }
            }
            0x8026C570 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[11] = n.r[13] & 0xFFFFu64;
                n.r[12] = n.r16((n.r[10] as u32).wrapping_add(0xE)) as u64;
                n.r[25] = n.r16((n.r[10] as u32).wrapping_add(0x10)) as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026C538; return; }
                    cur_pc = 0x8026C538;
                } else {
                    cur_pc = 0x8026C590;
                }
            }
            0x8026C590 => {
                cyc += 4;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x18), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x8026C59C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c59c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C59C => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[9] as u16);
                n.r[10] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as u64;
                n.r[13] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C6A0; return;
                } else {
                    cur_pc = 0x8026C5C0;
                }
            }
            0x8026C5C0 => {
                cyc += 12;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[8] as u32);
                n.r[24] = n.r16(n.r[8] as u32) as u64;
                n.r[15] = n.r[24] & 0x20u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C674; return;
                } else {
                    cur_pc = 0x8026C5F0;
                }
            }
            0x8026C5F0 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0x80000u64;
                n.r[10] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r[10] & n.r[1];
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C63C; return;
                } else {
                    cur_pc = 0x8026C608;
                }
            }
            0x8026C608 => {
                cyc += 5;
                n.r[4] = n.r16(n.r[13] as u32) as u64;
                n.r[5] = n.r16((n.r[8] as u32).wrapping_add(0x6)) as u64;
                n.r[6] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                n.r[12] = ((n.r[4] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026C624;
                } else {
                    cur_pc = 0x8026C61C;
                }
            }
            0x8026C61C => {
                cyc += 3;
                n.r[1] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026C624;
            }
            0x8026C624 => {
                cyc += 3;
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF8026C630u64;
                n.r[7] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B498; return;
            }
            0x8026C630 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[25] as u32).wrapping_add(0x2), n.r[2] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C674; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026C63C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c63c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C63C => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[4] = n.r16(n.r[11] as u32) as u64;
                n.r[5] = n.r16((n.r[24] as u32).wrapping_add(0x6)) as u64;
                n.r[6] = n.r32((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                n.r[14] = ((n.r[4] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026C660;
                } else {
                    cur_pc = 0x8026C658;
                }
            }
            0x8026C658 => {
                cyc += 3;
                n.r[1] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026C660;
            }
            0x8026C660 => {
                cyc += 3;
                n.r[4] = n.r[14];
                n.r[31] = 0xFFFFFFFF8026C66Cu64;
                n.r[7] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B498; return;
            }
            0x8026C66C => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x2), n.r[2] as u16);
                cur_pc = 0x8026C674;
            }
            0x8026C674 => {
                cyc += 11;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[9] as u16);
                n.r[25] = n.r16((n.r[12] as u32).wrapping_add(0x10)) as u64;
                n.r[8] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as u64;
                n.r[13] = n.r[9] & 0xFFFFu64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C5C0; return;
                } else {
                    cur_pc = 0x8026C6A0;
                }
            }
            0x8026C6A0 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r[24] & 0x1u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8026C6C0;
                } else {
                    cur_pc = 0x8026C6B4;
                }
            }
            0x8026C6B4 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[10] as u8);
                cur_pc = 0x8026C6C0;
            }
            0x8026C6C0 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[12] & 0x2u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C6E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026C6D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c6d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C6D4 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF8026C6E0u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x8026C6E0 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0x100000u64;
                n.r[13] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r[13] & n.r[1];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8026C724;
                } else {
                    cur_pc = 0x8026C6F8;
                }
            }
            0x8026C6F8 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as u64;
                n.fpu_mtc1(18, n.r[14] as u32);
                let b_taken = (n.r[14] as i64) >= 0;
                n.fpu_w(32, 10, 18);
                if b_taken {
                    cur_pc = 0x8026C718;
                } else {
                    cur_pc = 0x8026C708;
                }
            }
            0x8026C708 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 16);
                cur_pc = 0x8026C718;
            }
            0x8026C718 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x44D8));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C7C0; return;
                } else {
                    cur_pc = 0x8026C724;
                }
            }
            0x8026C724 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.r[13] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.r[9] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[11] = ((n.r[13] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C75C; return;
                } else {
                    cur_pc = 0x8026C754;
                }
            }
            0x8026C754 => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026C75C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c75c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C75C => {
                cyc += 10;
                n.r[25] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_w(32, 8, 4);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x44D8));
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0x40000u64;
                n.r[10] = n.r[14] & n.r[1];
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8026C7C0;
                } else {
                    cur_pc = 0x8026C784;
                }
            }
            0x8026C784 => {
                cyc += 8;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.r[12] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[13] as u32).wrapping_add(0x8)) as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[8] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026C7AC;
                } else {
                    cur_pc = 0x8026C7A4;
                }
            }
            0x8026C7A4 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026C7AC;
            }
            0x8026C7AC => {
                cyc += 6;
                n.fpu_mtc1(6, n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_w(32, 18, 6);
                n.fpu_s(1, 16, 8, 18);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x44D8));
                cur_pc = 0x8026C7C0;
            }
            0x8026C7C0 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x44D8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x44D4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C91C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026C7D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c7d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C7D4 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x128));
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.fpu_s(1, 8, 4, 6);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x44F8));
                n.fpu_mtc1(10, n.r[25] as u32);
                n.fpu_s(2, 16, 8, 18);
                let b_taken = (n.r[25] as i64) >= 0;
                n.fpu_w(32, 4, 10);
                if b_taken {
                    cur_pc = 0x8026C814;
                } else {
                    cur_pc = 0x8026C804;
                }
            }
            0x8026C804 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 6);
                cur_pc = 0x8026C814;
            }
            0x8026C814 => {
                cyc += 12;
                n.fpu_s(0, 8, 16, 4);
                n.r[10] = 0x1u64;
                n.r[14] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_s(36, 18, 8, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C88C; return;
                } else {
                    cur_pc = 0x8026C844;
                }
            }
            0x8026C844 => {
                cyc += 12;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[10] = 0x1u64;
                n.fpu_s(1, 18, 8, 18);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_s(36, 18, 18, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C884; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026C874; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c874(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C874 => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(18);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[10] | n.r[1];
                if b_taken {
                    cur_pc = 0x8026C89C;
                } else {
                    cur_pc = 0x8026C884;
                }
            }
            0x8026C884 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x8026C89C;
                } else {
                    cur_pc = 0x8026C88C;
                }
            }
            0x8026C88C => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(18);
                let b_taken = (n.r[10] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026C884; return; }
                    cur_pc = 0x8026C884;
                } else {
                    cur_pc = 0x8026C89C;
                }
            }
            0x8026C89C => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4504), n.r[10] as u32);
                cur_pc = 0x8026C8A8;
            }
            0x8026C8A8 => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = 0x8u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E4), n.r[15] as u16);
                n.r[24] = n.r16((n.r[9] as u32).wrapping_add(0x14)) as u64;
                let b_taken = n.r[24] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x13A), n.r[24] as u16);
                if b_taken {
                    cur_pc = 0x8026C8D8;
                } else {
                    cur_pc = 0x8026C8C4;
                }
            }
            0x8026C8C4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[24];
                n.r[31] = 0xFFFFFFFF8026C8D8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026C8D8 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0x200000u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r[13] & n.r[1];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8026C8FC;
                } else {
                    cur_pc = 0x8026C8F0;
                }
            }
            0x8026C8F0 => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), n.r[8] as u8);
                cur_pc = 0x8026C8FC;
            }
            0x8026C8FC => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r[14] & 0x4u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C91C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026C910; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c910(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C910 => {
                cyc += 3;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[31] = 0xFFFFFFFF8026C91Cu64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x8026C91C => {
                cyc += 5;
                n.r[17] = 0xFFFFFFFF80370000u64;
                n.r[17] = n.r16((n.r[17] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[17] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x8026C948;
                } else {
                    cur_pc = 0x8026C930;
                }
            }
            0x8026C930 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CB08; return;
                } else {
                    cur_pc = 0x8026C938;
                }
            }
            0x8026C938 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CC1C; return;
                } else {
                    cur_pc = 0x8026C940;
                }
            }
            0x8026C940 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CCF0; return;
                } else {
                    cur_pc = 0x8026C948;
                }
            }
            0x8026C948 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0x100000u64;
                n.r[9] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r[9] & n.r[1];
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C9D0; return;
                } else {
                    cur_pc = 0x8026C960;
                }
            }
            0x8026C960 => {
                cyc += 13;
                n.r[12] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.r[13] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[14] as u32).wrapping_sub(0x18)) as i16 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[24] = ((n.r[9] as i32) >> 3) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026C99C; return;
                } else {
                    cur_pc = 0x8026C994;
                }
            }
            0x8026C994 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 3) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026C99C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026c99c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026C99C => {
                cyc += 10;
                n.r[12] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x44D4));
                n.fpu_w(32, 6, 10);
                n.r[13] = 0u64;
                n.fpu_s(60, 0, 16, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8026C9C8;
                } else {
                    cur_pc = 0x8026C9C4;
                }
            }
            0x8026C9C4 => {
                cyc += 2;
                n.r[13] = 0x1u64;
                cur_pc = 0x8026C9C8;
            }
            0x8026C9C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x11F), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CA98; return;
                } else {
                    cur_pc = 0x8026C9D0;
                }
            }
            0x8026C9D0 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[17] = n.r16((n.r[11] as u32).wrapping_add(0xC)) as u64;
                n.r[25] = if 0u64 < n.r[17] { 1 } else { 0 };
                n.r[17] = n.r[25];
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CA94; return;
                } else {
                    cur_pc = 0x8026C9E8;
                }
            }
            0x8026C9E8 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4504)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                let b_taken = (n.r[15] as i64) >= 0;
                n.fpu_w(32, 8, 4);
                if b_taken {
                    cur_pc = 0x8026CA18;
                } else {
                    cur_pc = 0x8026CA08;
                }
            }
            0x8026CA08 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(0, 8, 8, 18);
                cur_pc = 0x8026CA18;
            }
            0x8026CA18 => {
                cyc += 7;
                n.r[9] = n.r16((n.r[11] as u32).wrapping_add(0xC)) as u64;
                n.r[1] = 0x42700000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_s(3, 16, 8, 10);
                let b_taken = (n.r[9] as i64) >= 0;
                n.fpu_w(32, 4, 6);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CA44; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026CA34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ca34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CA34 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 18);
                cur_pc = 0x8026CA44;
            }
            0x8026CA44 => {
                cyc += 4;
                n.fpu_s(60, 0, 4, 16);
                n.r[17] = 0u64;
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8026CA58;
                } else {
                    cur_pc = 0x8026CA54;
                }
            }
            0x8026CA54 => {
                cyc += 2;
                n.r[17] = 0x1u64;
                cur_pc = 0x8026CA58;
            }
            0x8026CA58 => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    cur_pc = 0x8026CA94;
                } else {
                    cur_pc = 0x8026CA60;
                }
            }
            0x8026CA60 => {
                cyc += 8;
                n.r[17] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0x400000u64;
                n.r[24] = n.r[17] & n.r[1];
                n.r[17] = n.r[24];
                n.r[10] = if n.r[17] < 0x1u64 { 1 } else { 0 };
                n.r[17] = n.r[10];
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    cur_pc = 0x8026CA94;
                } else {
                    cur_pc = 0x8026CA80;
                }
            }
            0x8026CA80 => {
                cyc += 6;
                n.r[17] = 0xFFFFFFFF80370000u64;
                n.r[17] = n.r16((n.r[17] as u32).wrapping_sub(0x44E2)) as i16 as i64 as u64;
                n.r[12] = if 0u64 < n.r[17] { 1 } else { 0 };
                n.r[17] = n.r[12];
                n.r[17] = if n.r[17] < 0x1u64 { 1 } else { 0 };
                cur_pc = 0x8026CA94;
            }
            0x8026CA94 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x11F), n.r[17] as u8);
                cur_pc = 0x8026CA98;
            }
            0x8026CA98 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x11F)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CCF0; return;
                } else {
                    cur_pc = 0x8026CAA4;
                }
            }
            0x8026CAA4 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[25] as u32).wrapping_add(0x14)) as u64;
                let b_taken = n.r[8] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x13A), n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CAC8; return;
                } else {
                    cur_pc = 0x8026CAB4;
                }
            }
            0x8026CAB4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[31] = 0xFFFFFFFF8026CAC8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026cac8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CAC8 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r[15] & 0x2000u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8026CAE8;
                } else {
                    cur_pc = 0x8026CADC;
                }
            }
            0x8026CADC => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF8026CAE8u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x8026CAE8 => {
                cyc += 8;
                n.r[11] = 0x8u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E4), n.r[11] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4504), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CCF0; return;
                } else {
                    cur_pc = 0x8026CB08;
                }
            }
            0x8026CB08 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4504)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[13] as u32);
                let b_taken = (n.r[13] as i64) >= 0;
                n.fpu_w(32, 10, 8);
                if b_taken {
                    cur_pc = 0x8026CB38;
                } else {
                    cur_pc = 0x8026CB28;
                }
            }
            0x8026CB28 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 6);
                cur_pc = 0x8026CB38;
            }
            0x8026CB38 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x44F8));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x128));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(3, 16, 10, 18);
                n.fpu_s(60, 0, 4, 16);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x44C8));
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CCF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026CB5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026cb5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CB5C => {
                cyc += 11;
                n.w32((n.r[1] as u32).wrapping_sub(0x4504), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0x2u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E4), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[14] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x40u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8026CBA4;
                } else {
                    cur_pc = 0x8026CB88;
                }
            }
            0x8026CB88 => {
                cyc += 7;
                n.r[9] = 0x200u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44C4), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0x100u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44C2), n.r[11] as u16);
                if b_taken {
                    cur_pc = 0x8026CBBC;
                } else {
                    cur_pc = 0x8026CBA4;
                }
            }
            0x8026CBA4 => {
                cyc += 7;
                n.r[24] = 0x800u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44C4), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0x400u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44C2), n.r[12] as u16);
                cur_pc = 0x8026CBBC;
            }
            0x8026CBBC => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0x10000000u64;
                n.r[10] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r[10] & n.r[1];
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8026CBE0;
                } else {
                    cur_pc = 0x8026CBD4;
                }
            }
            0x8026CBD4 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[13] as u32).wrapping_add(0x1A), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x8026CBE8;
                } else {
                    cur_pc = 0x8026CBE0;
                }
            }
            0x8026CBE0 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x1A), 0u64 as u8);
                cur_pc = 0x8026CBE8;
            }
            0x8026CBE8 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[4] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.r[5] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as u64;
                n.r[31] = 0xFFFFFFFF8026CC00u64;
                n.r[6] = n.r16((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.cycles = cyc; n.pc = 0x8026F8A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026cc00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CC00 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[2] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CCF0; return;
                } else {
                    cur_pc = 0x8026CC10;
                }
            }
            0x8026CC10 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[9] as u32).wrapping_add(0x1A), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CCF0; return;
                } else {
                    cur_pc = 0x8026CC1C;
                }
            }
            0x8026CC1C => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x4504)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[25] as u32);
                let b_taken = (n.r[25] as i64) >= 0;
                n.fpu_w(32, 6, 8);
                if b_taken {
                    cur_pc = 0x8026CC4C;
                } else {
                    cur_pc = 0x8026CC3C;
                }
            }
            0x8026CC3C => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 6, 6, 10);
                cur_pc = 0x8026CC4C;
            }
            0x8026CC4C => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x44F8));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x128));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(3, 16, 6, 18);
                n.fpu_s(1, 8, 4, 16);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x4088));
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(60, 0, 10, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CCF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026CC84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026cc84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CC84 => {
                cyc += 12;
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0x1u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E4), n.r[8] as u16);
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0x2000000u64;
                n.r[15] = n.r[14] & n.r[1];
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8026CCC0;
                } else {
                    cur_pc = 0x8026CCB4;
                }
            }
            0x8026CCB4 => {
                cyc += 4;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), n.r[11] as u8);
                cur_pc = 0x8026CCC0;
            }
            0x8026CCC0 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r[9] & 0x100u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0xFFFFFFFFFFFFFF7Fu64;
                if b_taken {
                    cur_pc = 0x8026CCDC;
                } else {
                    cur_pc = 0x8026CCD4;
                }
            }
            0x8026CCD4 => {
                cyc += 3;
                n.r[10] = n.r[9] & n.r[1];
                n.w32((n.r[24] as u32).wrapping_add(0x8), n.r[10] as u32);
                cur_pc = 0x8026CCDC;
            }
            0x8026CCDC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E8), n.r[25] as u16);
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF54; return;
                } else {
                    cur_pc = 0x8026CCF0;
                }
            }
            0x8026CCF0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CD74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026CD04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026cd04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CD04 => {
                cyc += 15;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x128));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_s(2, 8, 4, 16);
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x4080));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_s(3, 6, 8, 10);
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x4078));
                n.fpu_s(33, 18, 6, 0);
                n.fpu_d(2, 16, 18, 4);
                n.fpu_d(0, 10, 16, 8);
                n.r[31] = 0xFFFFFFFF8026CD40u64;
                n.fpu_d(32, 12, 10, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x8026CD40 => {
                cyc += 14;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 6, 0, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(0, 4, 6, 18);
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x4070));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(2, 8, 4, 16);
                n.fpu_d(13, 10, 8, 0);
                n.r[14] = n.fpu_mfc1(10);
                n.w16((n.r[1] as u32).wrapping_sub(0x44E0), n.r[14] as u16);
                cur_pc = 0x8026CD74;
            }
            0x8026CD74 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF50; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026CD88; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026cd88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CD88 => {
                cyc += 11;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x4068));
                n.fpu_s(2, 4, 6, 18);
                n.fpu_s(33, 16, 4, 0);
                n.fpu_d(60, 0, 8, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF50; return;
                } else {
                    cur_pc = 0x8026CDB4;
                }
            }
            0x8026CDB4 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[12] = n.r16(n.r[11] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1240)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[9] = ((n.r[12] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026CDD4;
                } else {
                    cur_pc = 0x8026CDCC;
                }
            }
            0x8026CDCC => {
                cyc += 3;
                n.r[1] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026CDD4;
            }
            0x8026CDD4 => {
                cyc += 6;
                n.w16((n.r[29] as u32).wrapping_add(0x136), n.r[9] as u16);
                n.r[10] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = n.r[9] & 0xFFFFu64;
                n.r[12] = n.r[9] & 0xFFFFu64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[24] = ((n.r[10] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CDF4; return;
                } else {
                    cur_pc = 0x8026CDEC;
                }
            }
            0x8026CDEC => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026CDF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026cdf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CDF4 => {
                cyc += 31;
                n.w16((n.r[29] as u32).wrapping_add(0x134), n.r[24] as u16);
                n.r[25] = n.r16((n.r[11] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC3800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[8] = (0u32.wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[11] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[15] = (0u32.wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[14] as u32);
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x13F)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0xFFFFu64;
                n.r[14] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[8] as u32);
                n.r[9] = ((n.r[14] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0xEF)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[15] as u32);
                n.r[8] = n.r[24] & 0xFFFFu64;
                n.r[10] = (0u32.wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 10);
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[13] as u32);
                n.r[1] = 0x43800000u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_w(32, 6, 6);
                n.r[5] = n.fpu_mfc1(10);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_w(32, 18, 18);
                n.r[6] = n.fpu_mfc1(6);
                cur_pc = 0x8026CE6C;
            }
            0x8026CE6C => {
                cyc += 3;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x18));
                cur_pc = 0x8026CE74;
            }
            0x8026CE74 => {
                cyc += 5;
                n.fpu_w(32, 16, 4);
                n.r[7] = n.fpu_mfc1(18);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF8026CE88u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5114; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ce88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CE88 => {
                cyc += 19;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = 0x1030000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x118), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[1] = n.r[1] | 0x1240u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r[8] & 0x10u64;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CF74; return;
                } else {
                    cur_pc = 0x8026CED4;
                }
            }
            0x8026CED4 => {
                cyc += 25;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x128));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_s(2, 16, 18, 4);
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x4060));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[6] = 0x40000000u64;
                n.r[7] = 0x0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x12C0)) as i32 as i64 as u64;
                n.fpu_s(3, 10, 16, 8);
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x4058));
                n.r[1] = 0x3F800000u64;
                n.fpu_s(33, 6, 10, 0);
                n.fpu_d(2, 4, 6, 18);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(1, 8, 16, 4);
                n.fpu_d(32, 10, 8, 0);
                n.r[5] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF8026CF38u64;
                n.cycles = cyc; n.pc = 0x802D55A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026cf38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CF38 => {
                cyc += 15;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = 0x1020000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x114), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x114)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x12C0u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026CFC4; return;
                } else {
                    cur_pc = 0x8026CF74;
                }
            }
            0x8026CF74 => {
                cyc += 6;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8026CF8Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x12C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            0x8026CF8C => {
                cyc += 15;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[13] = 0x1020000u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x110), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[8] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x110)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[1] = n.r[1] | 0x12C0u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8026CFC4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026cfc4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026CFC4 => {
                cyc += 19;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[24] = 0x1040000u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[12] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[1] = n.r[1] | 0x1300u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                cur_pc = 0x8026D00C;
            }
            0x8026D00C => {
                cyc += 10;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[10] & 0x8u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D104; return;
                } else {
                    cur_pc = 0x8026D034;
                }
            }
            0x8026D034 => {
                cyc += 6;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[13] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1300)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.fpu_w(32, 16, 18);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D05C; return;
                } else {
                    cur_pc = 0x8026D04C;
                }
            }
            0x8026D04C => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 4);
                n.cycles = cyc; n.pc = 0x8026D05C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d05c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D05C => {
                cyc += 15;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.fpu_s(2, 10, 16, 8);
                n.r[1] = 0x447A0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.fpu_s(2, 18, 10, 6);
                n.fpu_mtc1(10, n.r[14] as u32);
                n.fpu_s(3, 16, 18, 4);
                n.fpu_w(32, 18, 10);
                n.r[5] = n.fpu_mfc1(16);
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[1] = 0x4F800000u64;
                if b_taken {
                    cur_pc = 0x8026D0A4;
                } else {
                    cur_pc = 0x8026D098;
                }
            }
            0x8026D098 => {
                cyc += 4;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(0, 18, 18, 4);
                cur_pc = 0x8026D0A4;
            }
            0x8026D0A4 => {
                cyc += 9;
                n.fpu_s(2, 16, 18, 8);
                n.r[1] = 0x447A0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[7] = 0x3F800000u64;
                n.fpu_s(2, 10, 16, 6);
                n.fpu_s(3, 18, 10, 4);
                n.r[6] = n.fpu_mfc1(18);
                n.r[31] = 0xFFFFFFFF8026D0C8u64;
                n.cycles = cyc; n.pc = 0x802D5AD4; return;
            }
            0x8026D0C8 => {
                cyc += 15;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[15] = 0x1040000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x104), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x1300u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D1B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026D104; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d104(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D104 => {
                cyc += 6;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[8] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1300)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                n.fpu_w(32, 16, 8);
                if b_taken {
                    cur_pc = 0x8026D12C;
                } else {
                    cur_pc = 0x8026D11C;
                }
            }
            0x8026D11C => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 6);
                cur_pc = 0x8026D12C;
            }
            0x8026D12C => {
                cyc += 10;
                n.r[1] = 0x447A0000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.fpu_s(3, 4, 16, 10);
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_w(32, 8, 18);
                n.r[5] = n.fpu_mfc1(4);
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[1] = 0x4F800000u64;
                if b_taken {
                    cur_pc = 0x8026D160;
                } else {
                    cur_pc = 0x8026D154;
                }
            }
            0x8026D154 => {
                cyc += 4;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 8, 8, 6);
                cur_pc = 0x8026D160;
            }
            0x8026D160 => {
                cyc += 7;
                n.r[1] = 0x447A0000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[7] = 0x3F800000u64;
                n.fpu_s(3, 10, 8, 16);
                n.r[6] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF8026D17Cu64;
                n.cycles = cyc; n.pc = 0x802D5AD4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d17c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D17C => {
                cyc += 15;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = 0x1040000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x100), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[1] = n.r[1] | 0x1300u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[12] as u32);
                cur_pc = 0x8026D1B4;
            }
            0x8026D1B4 => {
                cyc += 19;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xFC), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[8] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x31Du64;
                n.r[24] = 0x500000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x4340u64;
                n.r[14] = 0xFFFFFFFFFCFF0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF8), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026D1FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d1fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D1FC => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[15] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0xFFFFu64;
                n.r[9] = 0xFFFFFFFFFFFE0000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x793Cu64;
                n.r[24] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF4), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                cur_pc = 0x8026D234;
            }
            0x8026D234 => {
                cyc += 19;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xF0), n.r[11] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[12] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[11] = 0x204u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026D27C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d27c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D27C => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                cur_pc = 0x8026D2B4;
            }
            0x8026D2B4 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r[15] & 0x200u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D2F0; return;
                } else {
                    cur_pc = 0x8026D2C4;
                }
            }
            0x8026D2C4 => {
                cyc += 12;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[10] = 0x6000000u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF98B0)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x8026D2F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d2f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D2F0 => {
                cyc += 14;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[10] & 0x8u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8026D37C;
                } else {
                    cur_pc = 0x8026D328;
                }
            }
            0x8026D328 => {
                cyc += 7;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[7] = 0x3F800000u64;
                n.r[5] = n.fpu_mfc1(4);
                n.r[6] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF8026D344u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5AD4; return;
            }
            0x8026D344 => {
                cyc += 15;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[25] = 0x1000000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.r[1] = n.r[1] | 0x1280u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                cur_pc = 0x8026D37C;
            }
            0x8026D37C => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[10] & 0x20u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D74C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026D390; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d390(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D390 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D74C; return;
                } else {
                    cur_pc = 0x8026D3A4;
                }
            }
            0x8026D3A4 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x44C4)) as u64;
                n.r[1] = 0x800u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), 0u32);
                let b_taken = n.r[14] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0xD4), 0u32);
                if b_taken {
                    cur_pc = 0x8026D3F8;
                } else {
                    cur_pc = 0x8026D3BC;
                }
            }
            0x8026D3BC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0xC12)) as i8 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (31i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026D3F0;
                } else {
                    cur_pc = 0x8026D3D0;
                }
            }
            0x8026D3D0 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC14)) as i8 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (31i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026D3F0;
                } else {
                    cur_pc = 0x8026D3E4;
                }
            }
            0x8026D3E4 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D430; return;
                } else {
                    cur_pc = 0x8026D3F0;
                }
            }
            0x8026D3F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D430; return;
                } else {
                    cur_pc = 0x8026D3F8;
                }
            }
            0x8026D3F8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0xC11)) as i8 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (-30i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026D42C;
                } else {
                    cur_pc = 0x8026D40C;
                }
            }
            0x8026D40C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0xC13)) as i8 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (-30i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026D42C;
                } else {
                    cur_pc = 0x8026D420;
                }
            }
            0x8026D420 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D430; return;
                } else {
                    cur_pc = 0x8026D42C;
                }
            }
            0x8026D42C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), 0u32);
                n.cycles = cyc; n.pc = 0x8026D430; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d430(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D430 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44C2)) as u64;
                n.r[1] = 0x400u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026D480;
                } else {
                    cur_pc = 0x8026D444;
                }
            }
            0x8026D444 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC12)) as i8 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (-30i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026D478;
                } else {
                    cur_pc = 0x8026D458;
                }
            }
            0x8026D458 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0xC14)) as i8 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (-30i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026D478;
                } else {
                    cur_pc = 0x8026D46C;
                }
            }
            0x8026D46C => {
                cyc += 3;
                n.r[14] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x8026D4B8;
                } else {
                    cur_pc = 0x8026D478;
                }
            }
            0x8026D478 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), 0u32);
                if b_taken {
                    cur_pc = 0x8026D4B8;
                } else {
                    cur_pc = 0x8026D480;
                }
            }
            0x8026D480 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0xC11)) as i8 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (31i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026D4B4;
                } else {
                    cur_pc = 0x8026D494;
                }
            }
            0x8026D494 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC13)) as i8 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (31i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8026D4B4;
                } else {
                    cur_pc = 0x8026D4A8;
                }
            }
            0x8026D4A8 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8026D4B8;
                } else {
                    cur_pc = 0x8026D4B4;
                }
            }
            0x8026D4B4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), 0u32);
                cur_pc = 0x8026D4B8;
            }
            0x8026D4B8 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44C4)) as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xC28)) as u64;
                n.r[24] = n.r[11] & n.r[12];
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D4E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026D4D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d4d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D4D4 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0xC2A)) as u64;
                n.r[8] = n.r[10] & n.r[12];
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8026D4F4;
                } else {
                    cur_pc = 0x8026D4E8;
                }
            }
            0x8026D4E8 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D5C0; return;
                } else {
                    cur_pc = 0x8026D4F4;
                }
            }
            0x8026D4F4 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[4] = n.r16((n.r[14] as u32).wrapping_add(0xE)) as u64;
                n.r[31] = 0xFFFFFFFF8026D508u64;
                n.r[5] = n.r16((n.r[14] as u32).wrapping_add(0x18)) as u64;
                n.cycles = cyc; n.pc = 0x8026F82C; return;
            }
            0x8026D508 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xD2), n.r[2] as u16);
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x16)) as u64;
                let b_taken = n.r[9] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x13A), n.r[9] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D55C; return;
                } else {
                    cur_pc = 0x8026D51C;
                }
            }
            0x8026D51C => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0xD2)) as u64;
                n.r[11] = n.r16((n.r[25] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[15] == n.r[11];
                if b_taken {
                    cur_pc = 0x8026D548;
                } else {
                    cur_pc = 0x8026D52C;
                }
            }
            0x8026D52C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF8026D540u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026D540 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D55C; return;
                } else {
                    cur_pc = 0x8026D548;
                }
            }
            0x8026D548 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xD0u64;
                n.r[31] = 0xFFFFFFFF8026D55Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d55c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D55C => {
                cyc += 25;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xD2)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[10] as u32).wrapping_add(0x18)) as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[11] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x44D8));
                n.r[12] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[12] as u32);
                n.fpu_w(32, 6, 18);
                n.fpu_s(0, 16, 8, 6);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x44D8));
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[10] as u32).wrapping_add(0x18), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D74C; return;
                } else {
                    cur_pc = 0x8026D5C0;
                }
            }
            0x8026D5C0 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[8] as u32).wrapping_add(0x1A)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8026D5D8;
                } else {
                    cur_pc = 0x8026D5D0;
                }
            }
            0x8026D5D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0u64;
                if b_taken {
                    cur_pc = 0x8026D5DC;
                } else {
                    cur_pc = 0x8026D5D8;
                }
            }
            0x8026D5D8 => {
                cyc += 2;
                n.r[17] = 0x8000u64;
                cur_pc = 0x8026D5DC;
            }
            0x8026D5DC => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44C2)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xC28)) as u64;
                n.r[15] = n.r[17] | n.r[24];
                n.r[14] = n.r[15] & n.r[11];
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D638; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026D5FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d5fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D5FC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0x1A)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8026D614;
                } else {
                    cur_pc = 0x8026D60C;
                }
            }
            0x8026D60C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = 0u64;
                if b_taken {
                    cur_pc = 0x8026D618;
                } else {
                    cur_pc = 0x8026D614;
                }
            }
            0x8026D614 => {
                cyc += 2;
                n.r[18] = 0x8000u64;
                cur_pc = 0x8026D618;
            }
            0x8026D618 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44C2)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC2A)) as u64;
                n.r[10] = n.r[18] | n.r[25];
                n.r[13] = n.r[10] & n.r[8];
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8026D644;
                } else {
                    cur_pc = 0x8026D638;
                }
            }
            0x8026D638 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D74C; return;
                } else {
                    cur_pc = 0x8026D644;
                }
            }
            0x8026D644 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[4] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.r[5] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as u64;
                n.r[31] = 0xFFFFFFFF8026D65Cu64;
                n.r[6] = n.r16((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.cycles = cyc; n.pc = 0x8026F8A8; return;
            }
            0x8026D65C => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xD0), n.r[2] as u16);
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0xD0)) as u64;
                n.r[7] = 0x1u64;
                n.r[5] = n.r16((n.r[11] as u32).wrapping_add(0x10)) as u64;
                n.r[31] = 0xFFFFFFFF8026D678u64;
                n.r[4] = n.r16((n.r[11] as u32).wrapping_add(0xE)) as u64;
                n.cycles = cyc; n.pc = 0x8026F8A8; return;
            }
            0x8026D678 => {
                cyc += 3;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0xD0)) as u64;
                let b_taken = n.r[2] != n.r[14];
                if b_taken {
                    cur_pc = 0x8026D690;
                } else {
                    cur_pc = 0x8026D684;
                }
            }
            0x8026D684 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.w8((n.r[12] as u32).wrapping_add(0x1A), n.r[9] as u8);
                cur_pc = 0x8026D690;
            }
            0x8026D690 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[25] as u32).wrapping_add(0x16)) as u64;
                let b_taken = n.r[10] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x13A), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D6E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026D6A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d6a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D6A0 => {
                cyc += 4;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0xD0)) as u64;
                n.r[13] = n.r16((n.r[25] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[8] == n.r[13];
                if b_taken {
                    cur_pc = 0x8026D6CC;
                } else {
                    cur_pc = 0x8026D6B0;
                }
            }
            0x8026D6B0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[10];
                n.r[31] = 0xFFFFFFFF8026D6C4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026D6C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8026D6E0;
                } else {
                    cur_pc = 0x8026D6CC;
                }
            }
            0x8026D6CC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xD0u64;
                n.r[31] = 0xFFFFFFFF8026D6E0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026D6E0 => {
                cyc += 28;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xD0)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x44D8));
                n.r[11] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[11] as u32);
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.fpu_w(32, 4, 10);
                n.fpu_s(0, 8, 18, 4);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x44D8));
                n.w16((n.r[15] as u32).wrapping_add(0x18), n.r[25] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4504), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8026D74C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d74c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D74C => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[24] & 0x4000u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x100000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026DE8C; return;
                } else {
                    cur_pc = 0x8026D760;
                }
            }
            0x8026D760 => {
                cyc += 3;
                n.r[13] = n.r[24] & n.r[1];
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D84C; return;
                } else {
                    cur_pc = 0x8026D76C;
                }
            }
            0x8026D76C => {
                cyc += 3;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D7E0; return;
                } else {
                    cur_pc = 0x8026D778;
                }
            }
            0x8026D778 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x4504)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[25] as u32);
                let b_taken = (n.r[25] as i64) >= 0;
                n.fpu_w(32, 16, 6);
                if b_taken {
                    cur_pc = 0x8026D7A8;
                } else {
                    cur_pc = 0x8026D798;
                }
            }
            0x8026D798 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 10);
                cur_pc = 0x8026D7A8;
            }
            0x8026D7A8 => {
                cyc += 6;
                n.r[1] = 0x42700000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(8, n.r[12] as u32);
                n.fpu_s(3, 4, 16, 18);
                let b_taken = (n.r[12] as i64) >= 0;
                n.fpu_w(32, 6, 8);
                if b_taken {
                    cur_pc = 0x8026D7D0;
                } else {
                    cur_pc = 0x8026D7C0;
                }
            }
            0x8026D7C0 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 6, 6, 10);
                cur_pc = 0x8026D7D0;
            }
            0x8026D7D0 => {
                cyc += 4;
                n.fpu_s(60, 0, 4, 6);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D884; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026D7E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d7e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D7E0 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0x800000u64;
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[14] & n.r[1];
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8026D820;
                } else {
                    cur_pc = 0x8026D7F8;
                }
            }
            0x8026D7F8 => {
                cyc += 10;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x44D4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(1, 10, 18, 8);
                n.fpu_d(32, 4, 10, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x44D4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D884; return;
                } else {
                    cur_pc = 0x8026D820;
                }
            }
            0x8026D820 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x44D4));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 16, 6, 0);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_d(1, 8, 16, 18);
                n.fpu_d(32, 10, 8, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x44D4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D884; return;
                } else {
                    cur_pc = 0x8026D84C;
                }
            }
            0x8026D84C => {
                cyc += 15;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x44D8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x44D4));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x4050));
                n.fpu_s(1, 16, 4, 6);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(33, 4, 6, 0);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(2, 10, 18, 8);
                n.fpu_d(0, 16, 4, 10);
                n.fpu_d(32, 18, 16, 0);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x44D4));
                n.cycles = cyc; n.pc = 0x8026D884; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d884(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D884 => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0x10000u64;
                n.r[13] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r[13] & n.r[1];
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026DE98; return;
                } else {
                    cur_pc = 0x8026D89C;
                }
            }
            0x8026D89C => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), 0u32);
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0x40000u64;
                n.r[11] = n.r[10] & n.r[1];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8026D8C0;
                } else {
                    cur_pc = 0x8026D8B4;
                }
            }
            0x8026D8B4 => {
                cyc += 3;
                n.r[25] = 0x12u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0xCA), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x8026D8C8;
                } else {
                    cur_pc = 0x8026D8C0;
                }
            }
            0x8026D8C0 => {
                cyc += 3;
                n.r[12] = 0x1Cu64;
                n.w16((n.r[29] as u32).wrapping_add(0xCA), n.r[12] as u16);
                cur_pc = 0x8026D8C8;
            }
            0x8026D8C8 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC9FD0000u64;
                n.r[1] = n.r[1] | 0xFE7u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r[14] & n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF9BFF0000u64;
                n.r[1] = n.r[1] | 0x80B0u64;
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x8026D8FC;
                } else {
                    cur_pc = 0x8026D8F4;
                }
            }
            0x8026D8F4 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8026D90C;
                } else {
                    cur_pc = 0x8026D8FC;
                }
            }
            0x8026D8FC => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026D928; return;
                } else {
                    cur_pc = 0x8026D90C;
                }
            }
            0x8026D90C => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x66D0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x44BC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x44BC), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8026D928; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d928(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D928 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x66D0)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8026D950;
                } else {
                    cur_pc = 0x8026D938;
                }
            }
            0x8026D938 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x44BC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x44BC), n.r[15] as u32);
                cur_pc = 0x8026D950;
            }
            0x8026D950 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x44BC)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) < 0;
                n.r[1] = if (n.r[8] as i64) < (8i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8026D968;
                } else {
                    cur_pc = 0x8026D960;
                }
            }
            0x8026D960 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026D994;
                } else {
                    cur_pc = 0x8026D968;
                }
            }
            0x8026D968 => {
                cyc += 12;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x66D0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x44BC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x44BC), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[11] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x66D0), n.r[11] as u32);
                cur_pc = 0x8026D994;
            }
            0x8026D994 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[4] = n.r16((n.r[25] as u32).wrapping_add(0xE)) as u64;
                n.r[5] = n.r16((n.r[25] as u32).wrapping_add(0x10)) as u64;
                n.r[31] = 0xFFFFFFFF8026D9ACu64;
                n.r[6] = n.r16((n.r[25] as u32).wrapping_add(0x18)) as u64;
                n.cycles = cyc; n.pc = 0x8026F8A8; return;
            }
            0x8026D9AC => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[2] == n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026DC08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026D9BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026d9bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026D9BC => {
                cyc += 22;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x44BC)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0xCA)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[25] = 0x10u64;
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[7] = (0u32.wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[12] = ((n.r[24] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026DA1C; return;
                } else {
                    cur_pc = 0x8026DA14;
                }
            }
            0x8026DA14 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026DA1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026da1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DA1C => {
                cyc += 30;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[8] = n.r8((n.r[15] as u32).wrapping_add(0x90)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x91)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[10] = n.r8((n.r[15] as u32).wrapping_add(0x92)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[11] = n.r8((n.r[15] as u32).wrapping_add(0x94)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.r[25] = n.r8((n.r[15] as u32).wrapping_add(0x95)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u32);
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x96)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.r[12] = n.r8((n.r[15] as u32).wrapping_add(0x91)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                n.r[14] = n.r8((n.r[15] as u32).wrapping_add(0x92)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x94)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.r[10] = n.r8((n.r[15] as u32).wrapping_add(0x95)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[10] as u32);
                n.r[11] = n.r8((n.r[15] as u32).wrapping_add(0x96)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF8026DA94u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80276130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026da94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DA94 => {
                cyc += 21;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x44BC)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFDu64;
                n.r[7] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0xCA)) as i16 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[2] as u32);
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[11] = 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[13] = ((n.r[12] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026DAF0;
                } else {
                    cur_pc = 0x8026DAE8;
                }
            }
            0x8026DAE8 => {
                cyc += 3;
                n.r[1] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026DAF0;
            }
            0x8026DAF0 => {
                cyc += 7;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[8] = ((n.r[25] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026DB14;
                } else {
                    cur_pc = 0x8026DB0C;
                }
            }
            0x8026DB0C => {
                cyc += 3;
                n.r[1] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026DB14;
            }
            0x8026DB14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026DB1Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80276080; return;
            }
            0x8026DB1C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026DB2Cu64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80275DA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026db2c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DB2C => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[10] = 0x4700000u64;
                n.r[10] = n.r[10] | 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBF000000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1E00)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[9] = 0x280000u64;
                n.r[9] = n.r[9] | 0x323Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[25] as u32);
                n.w32(n.r[14] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.r[24] = 0x280000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x3C46u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026DBAC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026dbac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DBAC => {
                cyc += 24;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = 0xA14u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[14] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[8] = 0x141Eu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[8] as u32);
                cur_pc = 0x8026DC08;
            }
            0x8026DC08 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[4] = n.r16((n.r[9] as u32).wrapping_add(0xE)) as u64;
                n.r[31] = 0xFFFFFFFF8026DC1Cu64;
                n.r[5] = n.r16((n.r[9] as u32).wrapping_add(0x18)) as u64;
                n.cycles = cyc; n.pc = 0x8026F82C; return;
            }
            0x8026DC1C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[10] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[2] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026DE98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026DC2C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026dc2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DC2C => {
                cyc += 22;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x44BC)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0xCA)) as i16 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = 0x10u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[7] = (0u32.wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[10] = ((n.r[13] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026DC8C; return;
                } else {
                    cur_pc = 0x8026DC84;
                }
            }
            0x8026DC84 => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026DC8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026dc8c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DC8C => {
                cyc += 31;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x90)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x91)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x92)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[14] = n.r8((n.r[11] as u32).wrapping_add(0x94)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[9] = n.r8((n.r[11] as u32).wrapping_add(0x95)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[13] = n.r8((n.r[11] as u32).wrapping_add(0x96)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.r[10] = n.r8((n.r[11] as u32).wrapping_add(0x90)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                n.r[15] = n.r8((n.r[11] as u32).wrapping_add(0x91)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[15] as u32);
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x92)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0x94)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x95)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                n.r[14] = n.r8((n.r[11] as u32).wrapping_add(0x96)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF8026DD08u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80276130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026dd08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DD08 => {
                cyc += 21;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x44BC)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFDu64;
                n.r[7] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0xCA)) as i16 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[2] as u32);
                n.r[11] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.r[14] = 0x10u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[8] = ((n.r[10] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026DD64;
                } else {
                    cur_pc = 0x8026DD5C;
                }
            }
            0x8026DD5C => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026DD64;
            }
            0x8026DD64 => {
                cyc += 7;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[15] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026DD88;
                } else {
                    cur_pc = 0x8026DD80;
                }
            }
            0x8026DD80 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026DD88;
            }
            0x8026DD88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026DD90u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80276080; return;
            }
            0x8026DD90 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026DDA0u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80275DA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026dda0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DDA0 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[25] = 0x4700000u64;
                n.r[25] = n.r[25] | 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x1D80)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.r[10] = 0x280000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x323Cu64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[12] = 0x280000u64;
                n.r[12] = n.r[12] | 0x3C46u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8026DE20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026de20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DE20 => {
                cyc += 27;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.r[8] = 0xA14u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[11] as u32);
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[25] = 0x141Eu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x8026DE98;
                } else {
                    cur_pc = 0x8026DE8C;
                }
            }
            0x8026DE8C => {
                cyc += 4;
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x44D4));
                cur_pc = 0x8026DE98;
            }
            0x8026DE98 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x44D4));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(13, 4, 6, 0);
                n.r[14] = n.fpu_mfc1(4);
                n.w32((n.r[1] as u32).wrapping_sub(0x44D0), n.r[14] as u32);
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r[13] & 0x1000u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x20000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E52C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026DEC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026dec8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DEC8 => {
                cyc += 3;
                n.r[15] = n.r[13] & n.r[1];
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8026DEE4;
                } else {
                    cur_pc = 0x8026DED4;
                }
            }
            0x8026DED4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026DEDCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274868; return;
            }
            0x8026DEDC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                if b_taken {
                    cur_pc = 0x8026DEF0;
                } else {
                    cur_pc = 0x8026DEE4;
                }
            }
            0x8026DEE4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026DEECu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274998; return;
            }
            0x8026DEEC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                cur_pc = 0x8026DEF0;
            }
            0x8026DEF0 => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[24] as u16);
                n.r[11] = n.r16((n.r[12] as u32).wrapping_add(0x10)) as u64;
                n.r[25] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E4F8; return;
                } else {
                    cur_pc = 0x8026DF14;
                }
            }
            0x8026DF14 => {
                cyc += 12;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[13] as u32);
                n.r[15] = n.r16(n.r[13] as u32) as u64;
                n.r[12] = n.r[15] & 0x800u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E4CC; return;
                } else {
                    cur_pc = 0x8026DF44;
                }
            }
            0x8026DF44 => {
                cyc += 3;
                n.r[25] = n.r[15] & 0x400u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E4CC; return;
                } else {
                    cur_pc = 0x8026DF50;
                }
            }
            0x8026DF50 => {
                cyc += 3;
                n.r[11] = n.r[15] & 0x300u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026DF70; return;
                } else {
                    cur_pc = 0x8026DF5C;
                }
            }
            0x8026DF5C => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44FC)) as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E4CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026DF70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026df70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DF70 => {
                cyc += 15;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[10] as u32).wrapping_add(0x14)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x49F4)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[12] as u32);
                n.r[15] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r[15] & n.r[1];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8026DFB8;
                } else {
                    cur_pc = 0x8026DFAC;
                }
            }
            0x8026DFAC => {
                cyc += 3;
                n.r[14] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x92), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x8026DFC4;
                } else {
                    cur_pc = 0x8026DFB8;
                }
            }
            0x8026DFB8 => {
                cyc += 4;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[10] = (0u32.wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x92), n.r[10] as u16);
                cur_pc = 0x8026DFC4;
            }
            0x8026DFC4 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r[9] & n.r[1];
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8026DFE8;
                } else {
                    cur_pc = 0x8026DFDC;
                }
            }
            0x8026DFDC => {
                cyc += 3;
                n.r[12] = n.r16((n.r[8] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x90), n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026DFF4; return;
                } else {
                    cur_pc = 0x8026DFE8;
                }
            }
            0x8026DFE8 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[11] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x90), n.r[11] as u16);
                n.cycles = cyc; n.pc = 0x8026DFF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026dff4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026DFF4 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x8F), n.r[25] as u8);
                n.r[24] = n.r8((n.r[14] as u32).wrapping_add(0x25)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x8E), n.r[24] as u8);
                n.r[9] = n.r16(n.r[10] as u32) as u64;
                n.r[13] = n.r[9] & 0x1u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E034; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026E01C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

