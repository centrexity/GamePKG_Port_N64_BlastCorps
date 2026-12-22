// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802C2124 {
            if v_pc >= 0x802C2008 && v_pc <= 0x802C208C { f_802c2008(n); }
            else             if v_pc >= 0x802C209C && v_pc <= 0x802C20A4 { f_802c209c(n); }
            else { n.on_uncompiled(); return; }
        } else {
            if v_pc >= 0x802C2124 && v_pc <= 0x802C236C { f_802c2124(n); }
            else             if v_pc >= 0x802C2390 && v_pc <= 0x802C3FC8 { f_802c2390(n); }
            else             if v_pc >= 0x802C3FD0 && v_pc <= 0x802C3FFC { f_802c3fd0(n); }
            else { n.on_uncompiled(); return; }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802C2008 || nxt > 0x802C3FFC { return; }
    }
}

pub fn f_802c2008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C2008 => {
                cyc += 3;
                n.r[2] = n.r32((n.r[15] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[12];
                if b_taken {
                    cur_pc = 0x802C2020;
                } else {
                    cur_pc = 0x802C2014;
                }
            }
            0x802C2014 => {
                cyc += 4;
                n.w32((n.r[15] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x30), n.r[10] as u32);
                cur_pc = 0x802C2020;
            }
            0x802C2020 => {
                cyc += 3;
                n.r[2] = n.r32((n.r[15] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[12];
                if b_taken {
                    cur_pc = 0x802C2038;
                } else {
                    cur_pc = 0x802C202C;
                }
            }
            0x802C202C => {
                cyc += 4;
                n.w32((n.r[15] as u32).wrapping_add(0x38), n.r[8] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x40), n.r[10] as u32);
                cur_pc = 0x802C2038;
            }
            0x802C2038 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1FE4; return;
                } else {
                    cur_pc = 0x802C2040;
                }
            }
            0x802C2040 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C2054 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8074)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7828)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C2174; return;
                } else {
                    cur_pc = 0x802C2088;
                }
            }
            0x802C2088 => {
                cyc += 2;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802C208C;
            }
            0x802C208C => {
                cyc += 5;
                n.r[11] = n.r[14];
                n.r[12] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C209C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c209c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C209C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C2168; return;
                } else {
                    cur_pc = 0x802C20A4;
                }
            }
            0x802C20A4 => {
                cyc += 33;
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as u64;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_sub(0x24), n.r[15] as u32);
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as u64;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_sub(0x20), n.r[15] as u32);
                n.r[15] = n.r16((n.r[14] as u32).wrapping_sub(0x3E)) as u64;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_sub(0x1C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_sub(0x1C), n.r[15] as u32);
                n.r[15] = n.r16((n.r[14] as u32).wrapping_sub(0x3C)) as u64;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_sub(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_sub(0x18), n.r[15] as u32);
                n.r[15] = n.r16((n.r[14] as u32).wrapping_sub(0x3A)) as u64;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_sub(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C2124; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c2124(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C2124 => {
                cyc += 17;
                n.w32((n.r[8] as u32).wrapping_sub(0x14), n.r[15] as u32);
                n.r[15] = n.r16((n.r[14] as u32).wrapping_sub(0x38)) as u64;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_sub(0xC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_sub(0x10), n.r[15] as u32);
                n.r[15] = n.r16((n.r[14] as u32).wrapping_sub(0x36)) as u64;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_sub(0xC), n.r[15] as u32);
                n.r[15] = n.r16((n.r[14] as u32).wrapping_sub(0x34)) as u64;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_sub(0x8), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C209C; return;
                } else {
                    cur_pc = 0x802C2168;
                }
            }
            0x802C2168 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] != n.r[1];
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C208C; return;
                } else {
                    cur_pc = 0x802C2174;
                }
            }
            0x802C2174 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C21B8 => {
                cyc += 2;
                let b_taken = (0u64 as i64) >= 0;
                n.r[31] = 0xFFFFFFFF802C21C0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C25BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C21C0; return;
                }
            }
            0x802C22D0 => {
                cyc += 2;
                let b_taken = 0u64 == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C26D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C22D8; return;
                }
            }
            0x802C2324 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C232Cu64;
                n.cycles = cyc; n.pc = 0x84200400; return;
            }
            0x802C2348 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C2350u64;
                n.cycles = cyc; n.pc = 0x84200400; return;
            }
            0x802C236C => {
                cyc += 7;
                n.w64((n.r[24] as u32).wrapping_add(0x100), n.r[8]);
                n.cycles = cyc; n.pc = 0x8364236C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c2390(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C2390 => {
                cyc += 7;
                n.cycles = cyc; n.pc = 0x8364236C; return;
            }
            0x802C28E4 => {
                cyc += 11;
                n.w64((n.r[31] as u32).wrapping_add(0x101), n.r[31]);
                n.r[31] = ((n.r[1] as i64) >> 63) as u64;
                n.w64((n.r[31] as u32).wrapping_add(0x40), n.r[31]);
                let j_tgt = n.r[26] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C2A5C => {
                cyc += 5;
                if n.r[10] >= 0x101u64 { n.on_trap(0x802C2A5C); }
                n.r[31] = ((n.r[3] as i64) >> 63) as u64;
                n.w64((n.r[31] as u32).wrapping_add(0x20), n.r[31]);
                let j_tgt = n.r[1] as u32;
                if (n.r[10] as i64) < (1355i64) { n.on_trap(0x802C2A6C); }
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C2A70 => {
                cyc += 4;
                if n.r[10] == 0x54Du64 { n.on_trap(0x802C2A70); }
                if n.r[10] != 0x54Fu64 { n.on_trap(0x802C2A74); }
                let b_taken = (n.r[10] as i64) < 0;
                n.r[31] = 0xFFFFFFFF802C2A80u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C3FC0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C2A80; return;
                }
            }
            0x802C3804 => {
                cyc += 2;
                n.r[31] = ((n.r[3] as i64) >> 63) as u64;
                n.cycles = cyc; n.pc = 0x80380404; return;
            }
            0x802C3848 => {
                cyc += 2;
                n.r[31] = ((n.r[3] as i64) >> 63) as u64;
                n.cycles = cyc; n.pc = 0x80F40404; return;
            }
            0x802C386C => {
                cyc += 2;
                n.r[31] = ((n.r[3] as i64) >> 63) as u64;
                n.cycles = cyc; n.pc = 0x87940404; return;
            }
            0x802C3B44 => {
                cyc += 2;
                n.r[31] = ((n.r[3] as i64) >> 63) as u64;
                n.cycles = cyc; n.pc = 0x8A980808; return;
            }
            0x802C3FC0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C3FC8u64;
                n.cycles = cyc; n.pc = 0x848C3490; return;
            }
            0x802C3FC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C3FD0u64;
                n.cycles = cyc; n.pc = 0x849C34A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c3fd0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C3FD0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C3FD8u64;
                n.cycles = cyc; n.pc = 0x84AC34B0; return;
            }
            0x802C3FD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C3FE0u64;
                n.cycles = cyc; n.pc = 0x84BC34C0; return;
            }
            0x802C3FE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C3FE8u64;
                n.cycles = cyc; n.pc = 0x84CC34D0; return;
            }
            0x802C3FE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C3FF0u64;
                n.cycles = cyc; n.pc = 0x84DC34E0; return;
            }
            0x802C3FF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C3FF8u64;
                n.cycles = cyc; n.pc = 0x84EC34F0; return;
            }
            0x802C3FF8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C4000u64;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x23F0)) as i8 as i64 as u64;
                n.cycles = cyc; n.pc = 0x84FC3500; return;
            }
            0x802C3FFC => {
                cyc += 2;
                n.r[12] = n.r8((n.r[1] as u32).wrapping_add(0x23F0)) as i8 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4000; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

