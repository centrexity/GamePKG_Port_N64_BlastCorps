// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8025CF74 {
            if v_pc < 0x8025C7C0 {
                if v_pc < 0x8025C3DC {
                    if v_pc < 0x8025C198 {
                        if v_pc >= 0x8025C000 && v_pc <= 0x8025C048 { f_8025c000(n); }
                        else                         if v_pc >= 0x8025C050 && v_pc <= 0x8025C0CC { f_8025c050(n); }
                        else                         if v_pc >= 0x8025C0EC && v_pc <= 0x8025C17C { f_8025c0ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025C198 && v_pc <= 0x8025C218 { f_8025c198(n); }
                        else                         if v_pc >= 0x8025C230 && v_pc <= 0x8025C2C4 { f_8025c230(n); }
                        else                         if v_pc >= 0x8025C2CC && v_pc <= 0x8025C30C { f_8025c2cc(n); }
                        else                         if v_pc >= 0x8025C330 && v_pc <= 0x8025C39C { f_8025c330(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025C5A0 {
                        if v_pc >= 0x8025C3DC && v_pc <= 0x8025C44C { f_8025c3dc(n); }
                        else                         if v_pc >= 0x8025C45C && v_pc <= 0x8025C4D4 { f_8025c45c(n); }
                        else                         if v_pc >= 0x8025C508 && v_pc <= 0x8025C594 { f_8025c508(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025C5A0 && v_pc <= 0x8025C638 { f_8025c5a0(n); }
                        else                         if v_pc >= 0x8025C640 && v_pc <= 0x8025C6B8 { f_8025c640(n); }
                        else                         if v_pc >= 0x8025C6CC && v_pc <= 0x8025C738 { f_8025c6cc(n); }
                        else                         if v_pc >= 0x8025C74C && v_pc <= 0x8025C7B8 { f_8025c74c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8025CB5C {
                    if v_pc < 0x8025C95C {
                        if v_pc >= 0x8025C7C0 && v_pc <= 0x8025C82C { f_8025c7c0(n); }
                        else                         if v_pc >= 0x8025C840 && v_pc <= 0x8025C8D4 { f_8025c840(n); }
                        else                         if v_pc >= 0x8025C8E0 && v_pc <= 0x8025C940 { f_8025c8e0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025C95C && v_pc <= 0x8025C95C { f_8025c95c(n); }
                        else                         if v_pc >= 0x8025C9DC && v_pc <= 0x8025C9DC { f_8025c9dc(n); }
                        else                         if v_pc >= 0x8025CA5C && v_pc <= 0x8025CA5C { f_8025ca5c(n); }
                        else                         if v_pc >= 0x8025CADC && v_pc <= 0x8025CB30 { f_8025cadc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025CDA0 {
                        if v_pc >= 0x8025CB5C && v_pc <= 0x8025CBC0 { f_8025cb5c(n); }
                        else                         if v_pc >= 0x8025CBFC && v_pc <= 0x8025CC98 { f_8025cbfc(n); }
                        else                         if v_pc >= 0x8025CCA0 && v_pc <= 0x8025CCA0 { f_8025cca0(n); }
                        else                         if v_pc >= 0x8025CD20 && v_pc <= 0x8025CD20 { f_8025cd20(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025CDA0 && v_pc <= 0x8025CE3C { f_8025cda0(n); }
                        else                         if v_pc >= 0x8025CE40 && v_pc <= 0x8025CE40 { f_8025ce40(n); }
                        else                         if v_pc >= 0x8025CE74 && v_pc <= 0x8025CE74 { f_8025ce74(n); }
                        else                         if v_pc >= 0x8025CEF4 && v_pc <= 0x8025CEF4 { f_8025cef4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8025D81C {
                if v_pc < 0x8025D39C {
                    if v_pc < 0x8025D110 {
                        if v_pc >= 0x8025CF74 && v_pc <= 0x8025CF74 { f_8025cf74(n); }
                        else                         if v_pc >= 0x8025CFF4 && v_pc <= 0x8025CFF4 { f_8025cff4(n); }
                        else                         if v_pc >= 0x8025D074 && v_pc <= 0x8025D0F4 { f_8025d074(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025D110 && v_pc <= 0x8025D1B0 { f_8025d110(n); }
                        else                         if v_pc >= 0x8025D1B8 && v_pc <= 0x8025D258 { f_8025d1b8(n); }
                        else                         if v_pc >= 0x8025D25C && v_pc <= 0x8025D2EC { f_8025d25c(n); }
                        else                         if v_pc >= 0x8025D2F4 && v_pc <= 0x8025D394 { f_8025d2f4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025D610 {
                        if v_pc >= 0x8025D39C && v_pc <= 0x8025D410 { f_8025d39c(n); }
                        else                         if v_pc >= 0x8025D438 && v_pc <= 0x8025D4DC { f_8025d438(n); }
                        else                         if v_pc >= 0x8025D4E4 && v_pc <= 0x8025D564 { f_8025d4e4(n); }
                        else                         if v_pc >= 0x8025D578 && v_pc <= 0x8025D608 { f_8025d578(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025D610 && v_pc <= 0x8025D694 { f_8025d610(n); }
                        else                         if v_pc >= 0x8025D69C && v_pc <= 0x8025D6DC { f_8025d69c(n); }
                        else                         if v_pc >= 0x8025D71C && v_pc <= 0x8025D75C { f_8025d71c(n); }
                        else                         if v_pc >= 0x8025D79C && v_pc <= 0x8025D7DC { f_8025d79c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8025DBBC {
                    if v_pc < 0x8025D99C {
                        if v_pc >= 0x8025D81C && v_pc <= 0x8025D85C { f_8025d81c(n); }
                        else                         if v_pc >= 0x8025D89C && v_pc <= 0x8025D8DC { f_8025d89c(n); }
                        else                         if v_pc >= 0x8025D91C && v_pc <= 0x8025D95C { f_8025d91c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025D99C && v_pc <= 0x8025DA08 { f_8025d99c(n); }
                        else                         if v_pc >= 0x8025DA1C && v_pc <= 0x8025DAA4 { f_8025da1c(n); }
                        else                         if v_pc >= 0x8025DAAC && v_pc <= 0x8025DB2C { f_8025daac(n); }
                        else                         if v_pc >= 0x8025DB3C && v_pc <= 0x8025DBAC { f_8025db3c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025DDD0 {
                        if v_pc >= 0x8025DBBC && v_pc <= 0x8025DC2C { f_8025dbbc(n); }
                        else                         if v_pc >= 0x8025DC3C && v_pc <= 0x8025DCAC { f_8025dc3c(n); }
                        else                         if v_pc >= 0x8025DCBC && v_pc <= 0x8025DD2C { f_8025dcbc(n); }
                        else                         if v_pc >= 0x8025DD34 && v_pc <= 0x8025DDC8 { f_8025dd34(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025DDD0 && v_pc <= 0x8025DE50 { f_8025ddd0(n); }
                        else                         if v_pc >= 0x8025DE54 && v_pc <= 0x8025DE7C { f_8025de54(n); }
                        else                         if v_pc >= 0x8025DEF8 && v_pc <= 0x8025DF3C { f_8025def8(n); }
                        else                         if v_pc >= 0x8025DF6C && v_pc <= 0x8025DFFC { f_8025df6c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8025C000 || nxt > 0x8025DFFC { return; }
    }
}

pub fn f_8025c000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C000 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x8025C010;
                } else {
                    cur_pc = 0x8025C008;
                }
            }
            0x8025C008 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C070; return;
                } else {
                    cur_pc = 0x8025C010;
                }
            }
            0x8025C010 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    cur_pc = 0x8025C01C;
                } else {
                    cur_pc = 0x8025C018;
                }
            }
            0x8025C018 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C070; return;
                } else {
                    cur_pc = 0x8025C020;
                }
            }
            0x8025C01C => {
                cyc += 2;
                n.r[1] = 0x1000u64;
                cur_pc = 0x8025C020;
            }
            0x8025C020 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025C030;
                } else {
                    cur_pc = 0x8025C028;
                }
            }
            0x8025C028 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C050; return;
                } else {
                    cur_pc = 0x8025C030;
                }
            }
            0x8025C030 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C0CC; return;
                } else {
                    cur_pc = 0x8025C038;
                }
            }
            0x8025C038 => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x2u64;
                n.r[31] = 0xFFFFFFFF8025C048u64;
                n.r[6] = 0x3E800000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x8025C048 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C218; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C050; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c050(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C050 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8025C05Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8F90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8025C05C => {
                cyc += 3;
                n.r[4] = 0x2000u64;
                n.r[31] = 0xFFFFFFFF8025C068u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x8025C068 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C218; return;
                } else {
                    cur_pc = 0x8025C070;
                }
            }
            0x8025C070 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[12] as u8);
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8025C0B4;
                } else {
                    cur_pc = 0x8025C090;
                }
            }
            0x8025C090 => {
                cyc += 3;
                n.r[1] = 0x400u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025C0B4;
                } else {
                    cur_pc = 0x8025C09C;
                }
            }
            0x8025C09C => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x40u64;
                n.r[31] = 0xFFFFFFFF8025C0ACu64;
                n.r[6] = 0x3FA00000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x8025C0AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C218; return;
                } else {
                    cur_pc = 0x8025C0B4;
                }
            }
            0x8025C0B4 => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x40u64;
                n.r[31] = 0xFFFFFFFF8025C0C4u64;
                n.r[6] = 0x3F000000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x8025C0C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C218; return;
                } else {
                    cur_pc = 0x8025C0CC;
                }
            }
            0x8025C0CC => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8FDC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8FD4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8FA8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025C0ECu64;
                n.r[7] = 0x184u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c0ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C0EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C218; return;
                } else {
                    cur_pc = 0x8025C0F4;
                }
            }
            0x8025C0F4 => {
                cyc += 25;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6994)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x69AC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[8] as u32) as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC30), n.r[12] as u16);
                n.r[14] = n.r8((n.r[8] as u32).wrapping_add(0x3)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC32), n.r[14] as u8);
                n.r[15] = n.r8((n.r[8] as u32).wrapping_add(0x4)) as i8 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69A0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC33), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.w32((n.r[1] as u32).wrapping_add(0x69A0), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x8025C17C;
                } else {
                    cur_pc = 0x8025C158;
                }
            }
            0x8025C158 => {
                cyc += 10;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6994), n.r[9] as u32);
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69A0), n.r[14] as u32);
                cur_pc = 0x8025C17C;
            }
            0x8025C17C => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[10] = n.r[8] & 0x1000u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C1A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C198; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c198(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C198 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8025C218;
                } else {
                    cur_pc = 0x8025C1A0;
                }
            }
            0x8025C1A0 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x698C)) as u64;
                n.r[1] = 0x9u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x8025C218;
                } else {
                    cur_pc = 0x8025C1B4;
                }
            }
            0x8025C1B4 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC30)) as u64;
                n.r[1] = 0x8000u64;
                n.r[25] = n.r[13] & 0xC000u64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFFFFFF0000u64;
                if b_taken {
                    cur_pc = 0x8025C1E8;
                } else {
                    cur_pc = 0x8025C1CC;
                }
            }
            0x8025C1CC => {
                cyc += 8;
                n.r[1] = n.r[1] | 0x7FFFu64;
                n.r[24] = n.r[13] & n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r[24] & 0xFFFFu64;
                n.w16((n.r[1] as u32).wrapping_add(0xC30), n.r[24] as u16);
                n.r[14] = n.r[12] | 0x4000u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC30), n.r[14] as u16);
                cur_pc = 0x8025C1E8;
            }
            0x8025C1E8 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC30)) as u64;
                n.r[1] = 0x4000u64;
                n.r[9] = n.r[8] & 0xC000u64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0xFFFFFFFFFFFFBFFFu64;
                if b_taken {
                    cur_pc = 0x8025C218;
                } else {
                    cur_pc = 0x8025C200;
                }
            }
            0x8025C200 => {
                cyc += 7;
                n.r[10] = n.r[8] & n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r[10] & 0xFFFFu64;
                n.w16((n.r[1] as u32).wrapping_add(0xC30), n.r[10] as u16);
                n.r[15] = n.r[11] | 0x8000u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC30), n.r[15] as u16);
                cur_pc = 0x8025C218;
            }
            0x8025C218 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c230(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C230 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69C0), n.r[15] as u32);
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69C4), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF8025C274u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3520), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8025C5A0; return;
            }
            0x8025C274 => {
                cyc += 9;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0x1Fu64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x8025C2A4;
                } else {
                    cur_pc = 0x8025C298;
                }
            }
            0x8025C298 => {
                cyc += 4;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[13] as u32);
                cur_pc = 0x8025C2A4;
            }
            0x8025C2A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C2ACu64;
                n.cycles = cyc; n.pc = 0x8025C30C; return;
            }
            0x8025C2AC => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7340), n.r[2] as u32);
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7340)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C2FC; return;
                } else {
                    cur_pc = 0x8025C2C4;
                }
            }
            0x8025C2C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C2CCu64;
                n.cycles = cyc; n.pc = 0x802994F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c2cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C2CC => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x69F0)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                cur_pc = 0x8025C2FC;
            }
            0x8025C2FC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025C30C => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[15] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x8025C330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c330(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C330 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7340), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x69CC), 0u32);
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7340), n.r[9] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7340)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[10] as u32);
                n.r[1] = 0x8u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    cur_pc = 0x8025C39C;
                } else {
                    cur_pc = 0x8025C378;
                }
            }
            0x8025C378 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9030)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025C388u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8025C388 => {
                cyc += 5;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x733C), n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C558; return;
                } else {
                    cur_pc = 0x8025C39C;
                }
            }
            0x8025C39C => {
                cyc += 16;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[8] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[25] as u8);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[9] as u32);
                n.r[10] = n.r[15] & 0x2u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C3E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C3DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c3dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C3DC => {
                cyc += 4;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[11] as u32);
                cur_pc = 0x8025C3E8;
            }
            0x8025C3E8 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[14] = n.r[12] & 0x4u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8025C44C;
                } else {
                    cur_pc = 0x8025C3F8;
                }
            }
            0x8025C3F8 => {
                cyc += 22;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[13] as u32) as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[15] as u32);
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[9] = n.r8(n.r[10] as u32) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r[12] | n.r[11];
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[13] as u32);
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[24] as u32);
                cur_pc = 0x8025C44C;
            }
            0x8025C44C => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[10] = n.r[25] & 0x8u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C4C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C45C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c45c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C45C => {
                cyc += 13;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[11] as u32) as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[15] as u32);
                n.r[14] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[14];
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8025C4C4;
                } else {
                    cur_pc = 0x8025C490;
                }
            }
            0x8025C490 => {
                cyc += 13;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[24] as u32) as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[10] as u32);
                n.r[25] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[25];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025C490; return; }
                    cur_pc = 0x8025C490;
                } else {
                    cur_pc = 0x8025C4C4;
                }
            }
            0x8025C4C4 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[11] = n.r[12] & 0x10u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C53C; return;
                } else {
                    cur_pc = 0x8025C4D4;
                }
            }
            0x8025C4D4 => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[15] as u32) as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[24] as u32);
                n.r[8] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[8];
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C53C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C508; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c508(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C508 => {
                cyc += 13;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x69C0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[10] as u32) as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), n.r[11] as u32);
                n.r[12] = if 0u64 < n.r[16] { 1 } else { 0 };
                n.r[16] = n.r[12];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025C508; return; }
                    cur_pc = 0x8025C508;
                } else {
                    cur_pc = 0x8025C53C;
                }
            }
            0x8025C53C => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x69EC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[2] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69CC), n.r[15] as u32);
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x7340)) as i32 as i64 as u64;
                cur_pc = 0x8025C558;
            }
            0x8025C558 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025C56C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                cur_pc = 0x8025C574;
            }
            0x8025C574 => {
                cyc += 8;
                n.r[14] = n.r[4] & 0x1u64;
                n.r[6] = n.r[6] | n.r[14];
                n.r[24] = ((n.r[6] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32) >> 1) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = n.r[15];
                let b_taken = (n.r[5] as i64) > 0;
                n.r[6] = n.r[24];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025C574; return; }
                    cur_pc = 0x8025C574;
                } else {
                    cur_pc = 0x8025C594;
                }
            }
            0x8025C594 => {
                cyc += 3;
                n.r[2] = ((n.r[6] as u32) >> 1) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c5a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C5A0 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69F0), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69EC), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69E8), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x69DC), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_add(0x69D8), 0u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025C5D0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                cur_pc = 0x8025C5D8;
            }
            0x8025C5D8 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = if n.r[14] < 0x9u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C5EC;
                }
            }
            0x8025C5EC => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x6F90)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025C604 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C680; return;
                } else {
                    cur_pc = 0x8025C61C;
                }
            }
            0x8025C61C => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C680; return;
                } else {
                    cur_pc = 0x8025C624;
                }
            }
            0x8025C624 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x96u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C640; return;
                } else {
                    cur_pc = 0x8025C638;
                }
            }
            0x8025C638 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C640u64;
                n.r[4] = 0x803Eu64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c640(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C640 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x190u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025C65C;
                } else {
                    cur_pc = 0x8025C654;
                }
            }
            0x8025C654 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C65Cu64;
                n.r[4] = 0x8025u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C65C => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x2BCu64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C670;
                }
            }
            0x8025C670 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C678u64;
                n.r[4] = 0x8026u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C678 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C680;
                }
            }
            0x8025C680 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025C69C;
                } else {
                    cur_pc = 0x8025C694;
                }
            }
            0x8025C694 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C69Cu64;
                n.r[4] = 0x8027u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C69C => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x12Cu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025C6B8;
                } else {
                    cur_pc = 0x8025C6B0;
                }
            }
            0x8025C6B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C6B8u64;
                n.r[4] = 0x8028u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C6B8 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x1F4u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C6D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C6CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c6cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C6CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C6D4u64;
                n.r[4] = 0x8029u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C6D4 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x2BCu64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C6E8;
                }
            }
            0x8025C6E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C6F0u64;
                n.r[4] = 0x802Au64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C6F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C6F8;
                }
            }
            0x8025C6F8 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xB4u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025C714;
                } else {
                    cur_pc = 0x8025C70C;
                }
            }
            0x8025C70C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C714u64;
                n.r[4] = 0x802Bu64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C714 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x1D6u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C728;
                }
            }
            0x8025C728 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C730u64;
                n.r[4] = 0x802Cu64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C730 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C738;
                }
            }
            0x8025C738 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xB4u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C74C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c74c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C74C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C754u64;
                n.r[4] = 0x802Du64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C754 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C75C;
                }
            }
            0x8025C75C => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xB4u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C770;
                }
            }
            0x8025C770 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C778u64;
                n.r[4] = 0x802Eu64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C778 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C780;
                }
            }
            0x8025C780 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xB4u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C794;
                }
            }
            0x8025C794 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C79Cu64;
                n.r[4] = 0x802Fu64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C79C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C7A4;
                }
            }
            0x8025C7A4 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xB4u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C7B8;
                }
            }
            0x8025C7B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C7C0u64;
                n.r[4] = 0x8030u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c7c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C7C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C7C8;
                }
            }
            0x8025C7C8 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xB4u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025C7E4;
                } else {
                    cur_pc = 0x8025C7DC;
                }
            }
            0x8025C7DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C7E4u64;
                n.r[4] = 0x8031u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C7E4 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x1D6u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C7F8;
                }
            }
            0x8025C7F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C800u64;
                n.r[4] = 0x8032u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C800 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C808;
                }
            }
            0x8025C808 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xB4u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C81C;
                }
            }
            0x8025C81C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C824u64;
                n.r[4] = 0x8033u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C824 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    cur_pc = 0x8025C82C;
                }
            }
            0x8025C82C => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xB4u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C848; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C840; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c840(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C840 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025C848u64;
                n.r[4] = 0x8034u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025C848 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x82u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025C868;
                } else {
                    cur_pc = 0x8025C85C;
                }
            }
            0x8025C85C => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6A18), n.r[24] as u8);
                cur_pc = 0x8025C868;
            }
            0x8025C868 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025C878 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7410)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[4] as u32);
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[14] as u32);
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025CE2C; return;
                } else {
                    cur_pc = 0x8025C8B0;
                }
            }
            0x8025C8B0 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & 0x2u64;
                if b_taken {
                    cur_pc = 0x8025C8D4;
                } else {
                    cur_pc = 0x8025C8CC;
                }
            }
            0x8025C8CC => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025CE2C; return;
                } else {
                    cur_pc = 0x8025C8D4;
                }
            }
            0x8025C8D4 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025C8F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C8E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c8e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C8E0 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x6BA4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x8025C900;
                } else {
                    cur_pc = 0x8025C8F0;
                }
            }
            0x8025C8F0 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6BA4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x3C0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                cur_pc = 0x8025C900;
            }
            0x8025C900 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6BA8), 0u32);
                let b_taken = n.r[15] != 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x8025C924;
                } else {
                    cur_pc = 0x8025C918;
                }
            }
            0x8025C918 => {
                cyc += 4;
                n.w8((n.r[1] as u32).wrapping_add(0x6A10), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6A11), 0u64 as u8);
                cur_pc = 0x8025C924;
            }
            0x8025C924 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x6A04)) as i16 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025CDF8; return;
                } else {
                    cur_pc = 0x8025C940;
                }
            }
            0x8025C940 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x6BBC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < n.r[11] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025CCA0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025C95C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c95c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C95C => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[10] = 0x1030000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.r[11] = 0x2000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = 0x1020000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8025C9DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025c9dc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025C9DC => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x31Du64;
                n.r[14] = 0x500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x4340u64;
                n.r[10] = 0xFFFFFFFFFCFF0000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0xFFFFu64;
                n.r[11] = 0xFFFFFFFFFFFE0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x793Cu64;
                n.r[14] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = 0x204u64;
                n.r[11] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x8025CA5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ca5c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CA5C => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = 0x4300000u64;
                n.r[24] = n.r[24] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.w32(n.r[25] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFA8B0)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.r[9] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025CADC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025cadc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CADC => {
                cyc += 22;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0xA14u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = 0x141Eu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), 0u32);
                cur_pc = 0x8025CB30;
            }
            0x8025CB30 => {
                cyc += 12;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.r[8] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8025CB5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025cb5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CB5C => {
                cyc += 20;
                n.r[12] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6BBC)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5744), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5743), 0u64 as u8);
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[12] as u32);
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5742), 0u64 as u8);
                let b_taken = (n.r[12] as i64) >= 0;
                n.fpu_w(33, 6, 4);
                if b_taken {
                    cur_pc = 0x8025CBC0;
                } else {
                    cur_pc = 0x8025CBAC;
                }
            }
            0x8025CBAC => {
                cyc += 6;
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(0, 6, 6, 8);
                cur_pc = 0x8025CBC0;
            }
            0x8025CBC0 => {
                cyc += 15;
                n.r[1] = 0x40010000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.r[15] = 0x1u64;
                n.fpu_d(2, 16, 6, 10);
                n.r[14] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[15] as u32);
                n.fpu_d(36, 18, 16, 0);
                n.r[15] = n.fpu_cfc1(31);
                n.r[1] = n.r[15] & 0x4u64;
                n.r[15] = n.r[15] & 0x78u64;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025CC48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025CBFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025cbfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CBFC => {
                cyc += 13;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[15] = 0x1u64;
                n.fpu_d(1, 18, 16, 18);
                n.fpu_ctc1(31, n.r[15] as u32);
                n.fpu_d(36, 18, 18, 0);
                n.r[15] = n.fpu_cfc1(31);
                n.r[1] = n.r[15] & 0x4u64;
                n.r[15] = n.r[15] & 0x78u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8025CC40;
                } else {
                    cur_pc = 0x8025CC30;
                }
            }
            0x8025CC30 => {
                cyc += 4;
                n.r[15] = n.fpu_mfc1(18);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = n.r[15] | n.r[1];
                if b_taken {
                    cur_pc = 0x8025CC58;
                } else {
                    cur_pc = 0x8025CC40;
                }
            }
            0x8025CC40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x8025CC58;
                } else {
                    cur_pc = 0x8025CC48;
                }
            }
            0x8025CC48 => {
                cyc += 4;
                n.r[15] = n.fpu_mfc1(18);
                let b_taken = (n.r[15] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025CC40; return; }
                    cur_pc = 0x8025CC40;
                } else {
                    cur_pc = 0x8025CC58;
                }
            }
            0x8025CC58 => {
                cyc += 14;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x7B)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5741), n.r[15] as u8);
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (4i64) { 1 } else { 0 };
                n.fpu_ctc1(31, n.r[14] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025CB30; return;
                } else {
                    cur_pc = 0x8025CC90;
                }
            }
            0x8025CC90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025CC98u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025E1E0; return;
            }
            0x8025CC98 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025CE40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025CCA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025cca0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CCA0 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.r[11] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[10] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x31Du64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = 0xF0A0000u64;
                n.r[9] = n.r[9] | 0x4000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBA000000u64;
                n.r[13] = n.r[13] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8025CD20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025cd20(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CD20 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = 0x300000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = 0x10000u64;
                n.r[11] = n.r[11] | 0x1u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF64F0000u64;
                n.r[14] = n.r[14] | 0xC3BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025CDA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025cda0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CDA0 => {
                cyc += 20;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.r[14] = n.r[14] | 0x1402u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025CDF0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x8025E1E0; return;
            }
            0x8025CDF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025CE40; return;
                } else {
                    cur_pc = 0x8025CDF8;
                }
            }
            0x8025CDF8 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0x6A04)) as i16 as i64 as u64;
                let b_taken = n.r[8] != n.r[9];
                if b_taken {
                    cur_pc = 0x8025CE1C;
                } else {
                    cur_pc = 0x8025CE10;
                }
            }
            0x8025CE10 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6BBC), n.r[15] as u32);
                cur_pc = 0x8025CE1C;
            }
            0x8025CE1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025CE24u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025E1E0; return;
            }
            0x8025CE24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025CE40; return;
                } else {
                    cur_pc = 0x8025CE2C;
                }
            }
            0x8025CE2C => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025CE3Cu64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025D2B4; return;
            }
            0x8025CE3C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x8025CE40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ce40(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CE40 => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as i32) >> 3) as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ce74(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CE74 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6BA0), n.r[14] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w16(n.r[24] as u32, 0u64 as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x2), 0u64 as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[8] as u32).wrapping_add(0x4), 0u64 as u16);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[11] = 0x9E0u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[9] as u32).wrapping_add(0x6), 0u64 as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[10] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[12] as u32).wrapping_add(0xA), n.r[11] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025CEF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025cef4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CEF4 => {
                cyc += 33;
                n.r[25] = 0x14u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[13] as u32).wrapping_add(0xC), 0u64 as u8);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[14] as u32).wrapping_add(0xD), 0u64 as u8);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0x280u64;
                n.w8((n.r[15] as u32).wrapping_add(0xE), 0u64 as u8);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x9E0u64;
                n.w8((n.r[24] as u32).wrapping_add(0xF), 0u64 as u8);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[8] as u32).wrapping_add(0x10), n.r[25] as u16);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[9] as u32).wrapping_add(0x12), 0u64 as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[10] as u32).wrapping_add(0x14), 0u64 as u16);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[10] = 0x14u64;
                n.w16((n.r[11] as u32).wrapping_add(0x16), 0u64 as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[13] as u32).wrapping_add(0x18), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x8025CF74; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025cf74(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CF74 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0x4Fu64;
                n.w16((n.r[15] as u32).wrapping_add(0x1A), n.r[14] as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1C), 0u64 as u8);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[24] = 0x280u64;
                n.w8((n.r[25] as u32).wrapping_add(0x1D), 0u64 as u8);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[8] as u32).wrapping_add(0x1E), 0u64 as u8);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[9] as u32).wrapping_add(0x1F), 0u64 as u8);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[11] as u32).wrapping_add(0x20), n.r[10] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[13] as u32).wrapping_add(0x22), n.r[12] as u16);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[14] as u32).wrapping_add(0x24), 0u64 as u16);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[14] = 0x4Fu64;
                n.w16((n.r[15] as u32).wrapping_add(0x26), 0u64 as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025CFF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025cff4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025CFF4 => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[25] as u32).wrapping_add(0x28), n.r[24] as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[8] as u32).wrapping_add(0x2A), 0u64 as u16);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[9] as u32).wrapping_add(0x2C), 0u64 as u8);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[10] as u32).wrapping_add(0x2D), 0u64 as u8);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[11] as u32).wrapping_add(0x2E), 0u64 as u8);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[12] as u32).wrapping_add(0x2F), 0u64 as u8);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[13] as u32).wrapping_add(0x30), 0u64 as u16);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[15] as u32).wrapping_add(0x32), n.r[14] as u16);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[24] as u32).wrapping_add(0x34), 0u64 as u16);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x36), 0u64 as u16);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x38), 0u64 as u16);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025D074; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d074(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D074 => {
                cyc += 15;
                n.w16((n.r[9] as u32).wrapping_add(0x3A), 0u64 as u16);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x3C), 0u64 as u8);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x3D), 0u64 as u8);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x3E), 0u64 as u8);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6BA0)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x3F), 0u64 as u8);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6BA4), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x780)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025D0B0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8025D0F4;
                } else {
                    cur_pc = 0x8025D0CC;
                }
            }
            0x8025D0CC => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D110; return;
                } else {
                    cur_pc = 0x8025D0D4;
                }
            }
            0x8025D0D4 => {
                cyc += 8;
                n.r[14] = 0x490000u64;
                n.r[15] = 0x490000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF9E70)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFF5A0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D110; return;
                } else {
                    cur_pc = 0x8025D0F4;
                }
            }
            0x8025D0F4 => {
                cyc += 8;
                n.r[25] = 0x480000u64;
                n.r[8] = 0x490000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x7050)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF9E70)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8025D110; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d110(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D110 => {
                cyc += 9;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[7] = 0xCu64;
                n.r[31] = 0xFFFFFFFF8025D134u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x8025D134 => {
                cyc += 20;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r[11] & n.r[1];
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6BB0), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[8] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025D184 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                cur_pc = 0x8025D18C;
            }
            0x8025D18C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & 0x2u64;
                if b_taken {
                    cur_pc = 0x8025D1B0;
                } else {
                    cur_pc = 0x8025D1A8;
                }
            }
            0x8025D1A8 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D1F0; return;
                } else {
                    cur_pc = 0x8025D1B0;
                }
            }
            0x8025D1B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025D1B8u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8025D0B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d1b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D1B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025D1C0u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x8025D0B0; return;
            }
            0x8025D1C0 => {
                cyc += 12;
                n.r[8] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A16), n.r[8] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A12), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0xA5u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A00), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xDu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A02), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D2A4; return;
                } else {
                    cur_pc = 0x8025D1F0;
                }
            }
            0x8025D1F0 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0u64;
                n.r[1] = 0x40000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r[13] & n.r[1];
                if b_taken {
                    cur_pc = 0x8025D214;
                } else {
                    cur_pc = 0x8025D210;
                }
            }
            0x8025D210 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x8025D238;
                } else {
                    cur_pc = 0x8025D218;
                }
            }
            0x8025D214 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x8025D218;
            }
            0x8025D218 => {
                cyc += 8;
                n.w16((n.r[1] as u32).wrapping_add(0x6A16), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0x4u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A12), n.r[11] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x2Au64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A02), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D2A4; return;
                } else {
                    cur_pc = 0x8025D238;
                }
            }
            0x8025D238 => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0u64;
                n.r[1] = 0x10000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[9] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D25C; return;
                } else {
                    cur_pc = 0x8025D258;
                }
            }
            0x8025D258 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D274; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025D260; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d25c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D25C => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x8025D260;
            }
            0x8025D260 => {
                cyc += 5;
                n.w16((n.r[1] as u32).wrapping_add(0x6A16), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0x3u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A12), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x8025D2A4;
                } else {
                    cur_pc = 0x8025D274;
                }
            }
            0x8025D274 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025D27Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8025D0B0; return;
            }
            0x8025D27C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025D284u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x8025D0B0; return;
            }
            0x8025D284 => {
                cyc += 9;
                n.r[12] = 0x3u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A12), n.r[12] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A14), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0x10u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A00), n.r[13] as u16);
                cur_pc = 0x8025D2A4;
            }
            0x8025D2A4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025D2B4 => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0x8040000u64;
                n.r[1] = n.r[1] | 0xE21u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r[14] & n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0x10410000u64;
                cur_pc = 0x8025D2D4;
            }
            0x8025D2D4 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF38)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x8002u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[4] as u32);
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D2F4; return;
                } else {
                    cur_pc = 0x8025D2EC;
                }
            }
            0x8025D2EC => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D32C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025D2F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d2f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D2F4 => {
                cyc += 10;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x6A14)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A14), n.r[10] as u16);
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8025D384;
                } else {
                    cur_pc = 0x8025D31C;
                }
            }
            0x8025D31C => {
                cyc += 4;
                n.r[13] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A14), n.r[13] as u16);
                if b_taken {
                    cur_pc = 0x8025D384;
                } else {
                    cur_pc = 0x8025D32C;
                }
            }
            0x8025D32C => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0x1880000u64;
                n.r[1] = n.r[1] | 0x42u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[24] = n.r[14] & n.r[1];
                n.r[1] = 0x3160000u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[15] & n.r[1];
                if b_taken {
                    cur_pc = 0x8025D35C;
                } else {
                    cur_pc = 0x8025D354;
                }
            }
            0x8025D354 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8025D384;
                } else {
                    cur_pc = 0x8025D35C;
                }
            }
            0x8025D35C => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x6A14)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[12] as i64) > 0;
                n.w16((n.r[1] as u32).wrapping_add(0x6A14), n.r[10] as u16);
                if b_taken {
                    cur_pc = 0x8025D384;
                } else {
                    cur_pc = 0x8025D37C;
                }
            }
            0x8025D37C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A14), 0u64 as u16);
                cur_pc = 0x8025D384;
            }
            0x8025D384 => {
                cyc += 4;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r16((n.r[7] as u32).wrapping_add(0x6A12)) as u64;
                let b_taken = n.r[7] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D3B4; return;
                } else {
                    cur_pc = 0x8025D394;
                }
            }
            0x8025D394 => {
                cyc += 2;
                let b_taken = n.r[7] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D3D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025D39C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d39c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D39C => {
                cyc += 2;
                let b_taken = n.r[7] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x8025D410;
                } else {
                    cur_pc = 0x8025D3A4;
                }
            }
            0x8025D3A4 => {
                cyc += 2;
                let b_taken = n.r[7] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D454; return;
                } else {
                    cur_pc = 0x8025D3AC;
                }
            }
            0x8025D3AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    cur_pc = 0x8025D3B4;
                }
            }
            0x8025D3B4 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    cur_pc = 0x8025D3C8;
                }
            }
            0x8025D3C8 => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A12), n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    cur_pc = 0x8025D3D8;
                }
            }
            0x8025D3D8 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0x6A16)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.w16((n.r[1] as u32).wrapping_add(0x6A16), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    cur_pc = 0x8025D3F8;
                }
            }
            0x8025D3F8 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A16), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A12), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    cur_pc = 0x8025D410;
                }
            }
            0x8025D410 => {
                cyc += 10;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x6A00)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A00), n.r[12] as u16);
                n.r[14] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (17i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025D438; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d438(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D438 => {
                cyc += 7;
                n.r[15] = 0x10u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A00), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x3u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A12), n.r[24] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    cur_pc = 0x8025D454;
                }
            }
            0x8025D454 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025D4A8;
                } else {
                    cur_pc = 0x8025D468;
                }
            }
            0x8025D468 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x6A16)) as i16 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (129i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8025D490;
                } else {
                    cur_pc = 0x8025D480;
                }
            }
            0x8025D480 => {
                cyc += 4;
                n.r[11] = 0x80u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A16), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    cur_pc = 0x8025D490;
                }
            }
            0x8025D490 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x6A16)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A16), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    cur_pc = 0x8025D4A8;
                }
            }
            0x8025D4A8 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x200000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    cur_pc = 0x8025D4C0;
                }
            }
            0x8025D4C0 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    cur_pc = 0x8025D4C8;
                }
            }
            0x8025D4C8 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x6A16)) as i16 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFA)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4E4; return;
                } else {
                    cur_pc = 0x8025D4DC;
                }
            }
            0x8025D4DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A16), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D4F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025D4E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d4e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D4E4 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x6A16)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFA)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6A16), n.r[10] as u16);
                cur_pc = 0x8025D4F8;
            }
            0x8025D4F8 => {
                cyc += 28;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[9] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.r[14] = n.r[14] | 0x1301u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[25] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[13] as u32);
                cur_pc = 0x8025D564;
            }
            0x8025D564 => {
                cyc += 6;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x8025D578; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d578(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D578 => {
                cyc += 28;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = 0x500000u64;
                n.r[25] = n.r[25] | 0x4240u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFCFF0000u64;
                n.r[12] = n.r[12] | 0x97FFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFF2C0000u64;
                n.r[14] = n.r[14] | 0xFE7Fu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                cur_pc = 0x8025D5E4;
            }
            0x8025D5E4 => {
                cyc += 6;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                cur_pc = 0x8025D5F8;
            }
            0x8025D5F8 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D670; return;
                } else {
                    cur_pc = 0x8025D608;
                }
            }
            0x8025D608 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D670; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025D610; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d610(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D610 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x8025D670;
                } else {
                    cur_pc = 0x8025D624;
                }
            }
            0x8025D624 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x3560)) as i16 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x6A00)) as i16 as i64 as u64;
                n.r[12] = 0xFFu64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[14] = ((n.r[13] as i32) >> 2) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8025D64C;
                } else {
                    cur_pc = 0x8025D644;
                }
            }
            0x8025D644 => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x8025D64C;
            }
            0x8025D64C => {
                cyc += 6;
                n.r[15] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 16) as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x3F)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[10];
                n.w16((n.r[29] as u32).wrapping_add(0xB6), n.r[15] as u16);
                if b_taken {
                    cur_pc = 0x8025D67C;
                } else {
                    cur_pc = 0x8025D664;
                }
            }
            0x8025D664 => {
                cyc += 3;
                n.r[12] = 0xFFFFFFFFFFFFFF9Cu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0xB6), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x8025D67C;
                } else {
                    cur_pc = 0x8025D670;
                }
            }
            0x8025D670 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x6A00)) as i16 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xB6), n.r[11] as u16);
                cur_pc = 0x8025D67C;
            }
            0x8025D67C => {
                cyc += 4;
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r16((n.r[7] as u32).wrapping_add(0x6A12)) as u64;
                let b_taken = n.r[7] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D69C; return;
                } else {
                    cur_pc = 0x8025D68C;
                }
            }
            0x8025D68C => {
                cyc += 2;
                let b_taken = n.r[7] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D69C; return;
                } else {
                    cur_pc = 0x8025D694;
                }
            }
            0x8025D694 => {
                cyc += 2;
                let b_taken = n.r[7] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025DA1C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025D69C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d69c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D69C => {
                cyc += 16;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFA000000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0x6A16)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = 0x52u64;
                n.r[9] = n.r[25] & 0xFFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC0), 0u32);
                cur_pc = 0x8025D6D8;
            }
            0x8025D6D8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), 0u32);
                cur_pc = 0x8025D6DC;
            }
            0x8025D6DC => {
                cyc += 17;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFD100000u64;
                n.r[14] = n.r[14] | 0x9Bu64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[13] as u32);
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x6BB0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025D71C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d71c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D71C => {
                cyc += 16;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x47)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.r[24] = ((n.r[15] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0x1FFu64;
                n.r[9] = ((n.r[25] as u32) << 9) as i32 as i64 as u64;
                n.r[10] = n.r[9] | n.r[1];
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[11] = 0x7080000u64;
                n.r[11] = n.r[11] | 0x200u64;
                cur_pc = 0x8025D758;
            }
            0x8025D758 => {
                cyc += 2;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[11] as u32);
                cur_pc = 0x8025D75C;
            }
            0x8025D75C => {
                cyc += 17;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE6000000u64;
                n.r[1] = 0xFFFFFFFFF4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[10] as u32);
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r[13] & 0xFFFu64;
                n.cycles = cyc; n.pc = 0x8025D79C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d79c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D79C => {
                cyc += 16;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0xFFFu64;
                n.r[24] = n.r[15] | n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.r[12] = n.r[24] | n.r[10];
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r[15] & 0xFFFu64;
                cur_pc = 0x8025D7D8;
            }
            0x8025D7D8 => {
                cyc += 2;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                cur_pc = 0x8025D7DC;
            }
            0x8025D7DC => {
                cyc += 17;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 12) as i32 as i64 as u64;
                n.r[24] = n.r[9] | n.r[1];
                n.r[13] = n.r[11] & 0xFFFu64;
                n.r[14] = n.r[24] | n.r[13];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025D81C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d81c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D81C => {
                cyc += 16;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x47)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[13] as u32);
                n.r[10] = ((n.r[9] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0x1FFu64;
                n.r[11] = ((n.r[12] as u32) << 9) as i32 as i64 as u64;
                n.r[24] = n.r[11] | n.r[1];
                n.w32(n.r[13] as u32, n.r[24] as u32);
                cur_pc = 0x8025D858;
            }
            0x8025D858 => {
                cyc += 2;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                cur_pc = 0x8025D85C;
            }
            0x8025D85C => {
                cyc += 17;
                n.r[14] = 0x80000u64;
                n.r[14] = n.r[14] | 0x200u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[25] as u32);
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r[12] & 0xFFFu64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF2000000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r[15] & 0xFFFu64;
                n.r[13] = n.r[24] | n.r[1];
                n.cycles = cyc; n.pc = 0x8025D89C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d89c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D89C => {
                cyc += 16;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.r[9] = n.r[13] | n.r[25];
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r[24] & 0xFFFu64;
                n.r[15] = ((n.r[14] as u32) << 12) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0xFFFu64;
                n.r[12] = n.r[15] | n.r[10];
                cur_pc = 0x8025D8D8;
            }
            0x8025D8D8 => {
                cyc += 2;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                cur_pc = 0x8025D8DC;
            }
            0x8025D8DC => {
                cyc += 17;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x6A02)) as i16 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0xFFFu64;
                n.r[11] = ((n.r[12] as u32) << 12) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[24] as u32);
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025D91C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d91c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D91C => {
                cyc += 16;
                n.r[24] = n.r[11] | n.r[1];
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r[15] & 0xFFFu64;
                n.r[12] = n.r[24] | n.r[10];
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x6A02)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r[9] & 0xFFFu64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8025D958;
            }
            0x8025D958 => {
                cyc += 2;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                cur_pc = 0x8025D95C;
            }
            0x8025D95C => {
                cyc += 17;
                n.r[14] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r[14] & 0xFFFu64;
                n.r[24] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[25] = n.r[24] | n.r[13];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025D99C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025d99c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025D99C => {
                cyc += 16;
                n.r[13] = n.r[24] & 0xFFFFu64;
                n.r[15] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.r[10] = n.r[15] & 0xFFFFu64;
                n.r[25] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = n.r[25] | n.r[10];
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB2000000u64;
                n.r[15] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                cur_pc = 0x8025D9D8;
            }
            0x8025D9D8 => {
                cyc += 2;
                n.r[15] = n.r[15] | 0x400u64;
                cur_pc = 0x8025D9DC;
            }
            0x8025D9DC => {
                cyc += 6;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (150i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D6DC; return;
                } else {
                    cur_pc = 0x8025D9F4;
                }
            }
            0x8025D9F4 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (150i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025D6D8; return;
                } else {
                    cur_pc = 0x8025DA08;
                }
            }
            0x8025DA08 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x6A12)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E16C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025DA1C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025da1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DA1C => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[14] = 0xFFFFFFFFFCFF0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x97FFu64;
                n.r[13] = 0xFFFFFFFFFF2D0000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0xFEFFu64;
                n.r[10] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[9] = 0x14u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0x6A14)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                cur_pc = 0x8025DA9C;
            }
            0x8025DA9C => {
                cyc += 2;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[14] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025DAAC; return;
                } else {
                    cur_pc = 0x8025DAA4;
                }
            }
            0x8025DAA4 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025DAAC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025daac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DAAC => {
                cyc += 5;
                n.r[24] = n.r[14] & 0xFFu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC0), 0u32);
                cur_pc = 0x8025DABC;
            }
            0x8025DABC => {
                cyc += 27;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFD100000u64;
                n.r[10] = n.r[10] | 0x117u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[25] as u32);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x6BB0)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x47)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.r[11] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = n.r[11] & 0x1FFu64;
                n.r[24] = ((n.r[14] as u32) << 9) as i32 as i64 as u64;
                cur_pc = 0x8025DB24;
            }
            0x8025DB24 => {
                cyc += 3;
                n.r[13] = n.r[24] | n.r[1];
                n.w32(n.r[9] as u32, n.r[13] as u32);
                cur_pc = 0x8025DB2C;
            }
            0x8025DB2C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = 0x7080000u64;
                n.r[15] = n.r[15] | 0x200u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8025DB3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025db3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DB3C => {
                cyc += 27;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE6000000u64;
                n.r[1] = 0xFFFFFFFFF4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = n.r[25] & 0xFFFu64;
                n.r[12] = ((n.r[10] as u32) << 12) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.r[11] = n.r[12] | n.r[1];
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x8025DBA4;
            }
            0x8025DBA4 => {
                cyc += 3;
                n.r[15] = n.r[9] & 0xFFFu64;
                n.r[25] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                cur_pc = 0x8025DBAC;
            }
            0x8025DBAC => {
                cyc += 5;
                n.r[10] = n.r[25] | n.r[1];
                n.r[12] = n.r[10] | 0xFCu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025DBBC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025dbbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DBBC => {
                cyc += 27;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x47)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.r[13] = ((n.r[24] as i32) >> 3) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = n.r[13] & 0x1FFu64;
                n.r[15] = ((n.r[9] as u32) << 9) as i32 as i64 as u64;
                n.r[25] = n.r[15] | n.r[1];
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0x80000u64;
                n.r[12] = n.r[12] | 0x200u64;
                cur_pc = 0x8025DC24;
            }
            0x8025DC24 => {
                cyc += 3;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                cur_pc = 0x8025DC2C;
            }
            0x8025DC2C => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF2000000u64;
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8025DC3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025dc3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DC3C => {
                cyc += 27;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = n.r[9] & 0xFFFu64;
                n.r[25] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.r[10] = n.r[25] | n.r[1];
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r[24] & 0xFFFu64;
                n.r[9] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[15] = n.r[9] | 0xFCu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.r[10] = 0x500000u64;
                cur_pc = 0x8025DCA4;
            }
            0x8025DCA4 => {
                cyc += 3;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                cur_pc = 0x8025DCAC;
            }
            0x8025DCAC => {
                cyc += 5;
                n.r[10] = n.r[10] | 0x4240u64;
                n.r[24] = 0xFFFFFFFFFCFF0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025DCBC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025dcbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DCBC => {
                cyc += 27;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x97FFu64;
                n.r[9] = 0xFFFFFFFFFF2D0000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0xFEFFu64;
                n.r[12] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.w32(n.r[13] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x6A14)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                cur_pc = 0x8025DD24;
            }
            0x8025DD24 => {
                cyc += 2;
                let b_taken = (n.r[14] as i64) >= 0;
                n.r[24] = ((n.r[14] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025DD34; return;
                } else {
                    cur_pc = 0x8025DD2C;
                }
            }
            0x8025DD2C => {
                cyc += 3;
                n.r[1] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025DD34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025dd34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DD34 => {
                cyc += 12;
                n.r[13] = n.r[24] & 0xFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[25] as u32);
                let b_taken = (n.r[24] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8025DD6C;
                } else {
                    cur_pc = 0x8025DD64;
                }
            }
            0x8025DD64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[24];
                if b_taken {
                    cur_pc = 0x8025DD70;
                } else {
                    cur_pc = 0x8025DD6C;
                }
            }
            0x8025DD6C => {
                cyc += 2;
                n.r[8] = 0u64;
                cur_pc = 0x8025DD70;
            }
            0x8025DD70 => {
                cyc += 5;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0xB6)) as i16 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x45)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8025DD8C;
                } else {
                    cur_pc = 0x8025DD84;
                }
            }
            0x8025DD84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r[15];
                if b_taken {
                    cur_pc = 0x8025DD90;
                } else {
                    cur_pc = 0x8025DD8C;
                }
            }
            0x8025DD8C => {
                cyc += 2;
                n.r[7] = 0u64;
                cur_pc = 0x8025DD90;
            }
            0x8025DD90 => {
                cyc += 14;
                n.r[10] = n.r[8] & 0xFFFu64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[11] = n.r[12] | n.r[1];
                n.r[25] = n.r[7] & 0xFFFu64;
                n.r[14] = n.r[25] | n.r[11];
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025DDD0; return;
                } else {
                    cur_pc = 0x8025DDC8;
                }
            }
            0x8025DDC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025DDD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025DDD0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ddd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DDD0 => {
                cyc += 2;
                n.r[8] = 0u64;
                cur_pc = 0x8025DDD4;
            }
            0x8025DDD4 => {
                cyc += 5;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0xB6)) as i16 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8025DDF0;
                } else {
                    cur_pc = 0x8025DDE8;
                }
            }
            0x8025DDE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r[11];
                if b_taken {
                    cur_pc = 0x8025DDF4;
                } else {
                    cur_pc = 0x8025DDF0;
                }
            }
            0x8025DDF0 => {
                cyc += 2;
                n.r[7] = 0u64;
                cur_pc = 0x8025DDF4;
            }
            0x8025DDF4 => {
                cyc += 21;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r[8] & 0xFFFu64;
                n.r[13] = ((n.r[24] as u32) << 12) as i32 as i64 as u64;
                n.r[14] = n.r[7] & 0xFFFu64;
                n.r[9] = n.r[14] | n.r[13];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.w32(n.r[11] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 10) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8025DE50;
                } else {
                    cur_pc = 0x8025DE48;
                }
            }
            0x8025DE48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025DE54; return;
                } else {
                    cur_pc = 0x8025DE50;
                }
            }
            0x8025DE50 => {
                cyc += 2;
                n.r[8] = 0u64;
                n.cycles = cyc; n.pc = 0x8025DE54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025de54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DE54 => {
                cyc += 7;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0xB6)) as i16 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 10) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8025DE78;
                } else {
                    cur_pc = 0x8025DE70;
                }
            }
            0x8025DE70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r[14];
                if b_taken {
                    cur_pc = 0x8025DE7C;
                } else {
                    cur_pc = 0x8025DE78;
                }
            }
            0x8025DE78 => {
                cyc += 2;
                n.r[7] = 0u64;
                cur_pc = 0x8025DE7C;
            }
            0x8025DE7C => {
                cyc += 32;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = (0u32.wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r[12] & 0xFFFFu64;
                n.r[11] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = n.r[13] & 0xFFFFu64;
                n.r[24] = n.r[9] | n.r[11];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB2000000u64;
                n.r[25] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x400u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025DEF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025def8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DEF8 => {
                cyc += 2;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x8025DEFC;
            }
            0x8025DEFC => {
                cyc += 3;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x6A14)) as i16 as i64 as u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025DF6C; return;
                } else {
                    cur_pc = 0x8025DF08;
                }
            }
            0x8025DF08 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFC9FD0000u64;
                n.r[1] = n.r[1] | 0xFE7u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r[12] & n.r[1];
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF9BFF0000u64;
                n.r[1] = n.r[1] | 0x80B0u64;
                let b_taken = n.r[24] != 0u64;
                n.r[25] = n.r[13] & n.r[1];
                if b_taken {
                    cur_pc = 0x8025DF3C;
                } else {
                    cur_pc = 0x8025DF34;
                }
            }
            0x8025DF34 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025DF6C; return;
                } else {
                    cur_pc = 0x8025DF3C;
                }
            }
            0x8025DF3C => {
                cyc += 13;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB9000000u64;
                n.r[14] = n.r[14] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[11] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0xF0A0000u64;
                n.r[10] = n.r[10] | 0x7008u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8025DF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025df6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025DF6C => {
                cyc += 21;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFCFF0000u64;
                n.r[25] = n.r[25] | 0x97FFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFF2C0000u64;
                n.r[11] = n.r[11] | 0xFE7Fu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFA000000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                cur_pc = 0x8025DFBC;
            }
            0x8025DFBC => {
                cyc += 13;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x6A14)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0xFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                cur_pc = 0x8025DFEC;
            }
            0x8025DFEC => {
                cyc += 2;
                let b_taken = (n.r[24] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x8025DFFC;
                } else {
                    cur_pc = 0x8025DFF4;
                }
            }
            0x8025DFF4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E000; return;
                } else {
                    cur_pc = 0x8025DFFC;
                }
            }
            0x8025DFFC => {
                cyc += 2;
                n.r[8] = 0u64;
                n.cycles = cyc; n.pc = 0x8025E000; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

