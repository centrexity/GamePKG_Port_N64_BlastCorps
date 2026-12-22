// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802223E4 {
            if v_pc < 0x80222200 {
                if v_pc >= 0x80222000 && v_pc <= 0x80222098 { f_80222000(n); }
                else                 if v_pc >= 0x802220A8 && v_pc <= 0x80222150 { f_802220a8(n); }
                else                 if v_pc >= 0x8022215C && v_pc <= 0x802221F0 { f_8022215c(n); }
                else { n.on_uncompiled(); return; }
            } else {
                if v_pc >= 0x80222200 && v_pc <= 0x802222A4 { f_80222200(n); }
                else                 if v_pc >= 0x802222AC && v_pc <= 0x80222328 { f_802222ac(n); }
                else                 if v_pc >= 0x80222358 && v_pc <= 0x802223C0 { f_80222358(n); }
                else { n.on_uncompiled(); return; }
            }
        } else {
            if v_pc < 0x802225B0 {
                if v_pc >= 0x802223E4 && v_pc <= 0x80222454 { f_802223e4(n); }
                else                 if v_pc >= 0x80222470 && v_pc <= 0x8022250C { f_80222470(n); }
                else                 if v_pc >= 0x80222520 && v_pc <= 0x802225A8 { f_80222520(n); }
                else { n.on_uncompiled(); return; }
            } else {
                if v_pc >= 0x802225B0 && v_pc <= 0x8022264C { f_802225b0(n); }
                else                 if v_pc >= 0x80222658 && v_pc <= 0x802226E4 { f_80222658(n); }
                else                 if v_pc >= 0x80222700 && v_pc <= 0x80222720 { f_80222700(n); }
                else { n.on_uncompiled(); return; }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80222000 || nxt > 0x80222720 { return; }
    }
}

pub fn f_80222000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80222000 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80222020;
                } else {
                    cur_pc = 0x8022200C;
                }
            }
            0x8022200C => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[31] = 0xFFFFFFFF80222020u64;
                n.r[4] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80221E98; return;
            }
            0x80222020 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80222030 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4A50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80222048u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80221E40; return;
            }
            0x80222048 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4A50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF8022205Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80221E40; return;
            }
            0x8022205C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8022206Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80221F58; return;
            }
            0x8022206C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8022207C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4B50)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80222098u64;
                n.r[5] = 0x190u64;
                n.cycles = cyc; n.pc = 0x80221F58; return;
            }
            0x80222098 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802220a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802220A8 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.r[25] = n.r[24] & 0x3u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80222128;
                } else {
                    cur_pc = 0x802220D8;
                }
            }
            0x802220D8 => {
                cyc += 20;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x2894)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x29)) as u64;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x2894)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A50), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2894), n.r[12] as u32);
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x3u64;
                n.r[1] = if n.r[14] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802220D8; return; }
                    cur_pc = 0x802220D8;
                } else {
                    cur_pc = 0x80222128;
                }
            }
            0x80222128 => {
                cyc += 10;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x2898)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF80220000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x2890)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0x3u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2898), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80222164; return;
                } else {
                    cur_pc = 0x80222150;
                }
            }
            0x80222150 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802221F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8022215C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8022215c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8022215C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80222258; return;
                } else {
                    cur_pc = 0x80222164;
                }
            }
            0x80222164 => {
                cyc += 5;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[11] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x80222188;
                } else {
                    cur_pc = 0x80222178;
                }
            }
            0x80222178 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x802221B0;
                } else {
                    cur_pc = 0x80222180;
                }
            }
            0x80222180 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802221D4;
                } else {
                    cur_pc = 0x80222188;
                }
            }
            0x80222188 => {
                cyc += 10;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2890), n.r[12] as u32);
                n.r[14] = 0x9u64;
                n.r[15] = n.r[13] & 0x3u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2898), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80222270; return;
                } else {
                    cur_pc = 0x802221B0;
                }
            }
            0x802221B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802221B8u64;
                n.cycles = cyc; n.pc = 0x8022207C; return;
            }
            0x802221B8 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2890), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2894), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2898), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80222270; return;
                } else {
                    cur_pc = 0x802221D4;
                }
            }
            0x802221D4 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2890), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2894), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2898), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80222270; return;
                } else {
                    cur_pc = 0x802221F0;
                }
            }
            0x802221F0 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x2898)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80222270; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80222200; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80222200(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80222200 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4A50)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[25] as u32) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x8022223C;
                } else {
                    cur_pc = 0x80222218;
                }
            }
            0x80222218 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80222220u64;
                n.cycles = cyc; n.pc = 0x80222030; return;
            }
            0x80222220 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2890), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2894), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2898), 0u32);
                if b_taken {
                    cur_pc = 0x80222270;
                } else {
                    cur_pc = 0x8022223C;
                }
            }
            0x8022223C => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2890), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2894), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2898), 0u32);
                if b_taken {
                    cur_pc = 0x80222270;
                } else {
                    cur_pc = 0x80222258;
                }
            }
            0x80222258 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2890), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2894), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x2898), 0u32);
                cur_pc = 0x80222270;
            }
            0x80222270 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80222290 => {
                cyc += 3;
                n.r[6] = n.r[4];
                n.r[7] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                cur_pc = 0x80222298;
            }
            0x80222298 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802222C8; return;
                } else {
                    cur_pc = 0x802222A4;
                }
            }
            0x802222A4 => {
                cyc += 2;
                let b_taken = n.r[7] != n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802222B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802222AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802222ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802222AC => {
                cyc += 3;
                n.r[14] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[6] as u32, n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x802222C8;
                } else {
                    cur_pc = 0x802222B8;
                }
            }
            0x802222B8 => {
                cyc += 4;
                n.r[6] = n.r[7];
                n.r[7] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = n.r[7] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802222A4; return;
                } else {
                    cur_pc = 0x802222C8;
                }
            }
            0x802222C8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802222D0 => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[15] = n.r[14] & 0x3u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0xC0u64;
                n.r[9] = n.r[8] & 0xFF3Fu64;
                n.r[10] = n.r[25] | n.r[9];
                n.r[14] = n.r[10] & 0xFFu64;
                n.r[12] = n.r[11] & 0x3u64;
                n.r[13] = n.r[12] & 0x3u64;
                n.r[15] = n.r[14] & 0xFFFCu64;
                n.w8((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u8);
                n.r[24] = n.r[13] | n.r[15];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u8);
                let b_taken = (n.r[11] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80222358; return;
                } else {
                    cur_pc = 0x80222328;
                }
            }
            0x80222328 => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[9] as u32) as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x25), n.r[12] as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80222328; return; }
                    cur_pc = 0x80222328;
                } else {
                    n.cycles = cyc; n.pc = 0x80222358; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80222358(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80222358 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF80222364u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x28C4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802226A0; return;
            }
            0x80222364 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x80222380;
                } else {
                    cur_pc = 0x8022236C;
                }
            }
            0x8022236C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF80222378u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x28C4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802226A0; return;
            }
            0x80222378 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8022236C; return; }
                    cur_pc = 0x8022236C;
                } else {
                    cur_pc = 0x80222380;
                }
            }
            0x80222380 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80222388u64;
                n.cycles = cyc; n.pc = 0x80222700; return;
            }
            0x80222388 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFC0000000u64;
                n.r[31] = 0xFFFFFFFF802223A0u64;
                n.w32(n.r[8] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80222690; return;
            }
            0x802223A0 => {
                cyc += 3;
                n.r[9] = n.r[2] & 0x2000u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802223C0;
                } else {
                    cur_pc = 0x802223AC;
                }
            }
            0x802223AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802223B4u64;
                n.cycles = cyc; n.pc = 0x80222690; return;
            }
            0x802223B4 => {
                cyc += 3;
                n.r[12] = n.r[2] & 0x2000u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802223AC; return; }
                    cur_pc = 0x802223AC;
                } else {
                    cur_pc = 0x802223C0;
                }
            }
            0x802223C0 => {
                cyc += 9;
                n.r[25] = 0xFFFFFFFFC0000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), 0u32);
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x28C4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802223E4u64;
                n.w32((n.r[1] as u32).wrapping_add(0x28C4), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80222720; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802223e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802223E4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80222400 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF8022241Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x80222700; return;
            }
            0x8022241C => {
                cyc += 14;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4D00)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF80222454u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80222720; return;
            }
            0x80222454 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80222470(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80222470 => {
                cyc += 24;
                n.r[9] = n.cop0_r32(12, cyc);
                n.r[2] = n.r[9] & 0xFF01u64;
                n.r[10] = 0xFFFFFFFFA4300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[2] = n.r[2] | n.r[10];
                n.r[1] = 0x3F0000u64;
                n.r[8] = n.r[4] & n.r[1];
                n.r[8] = ((n.r[8] as u32) >> 15) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x2960)) as u64;
                n.r[1] = 0xFFFFFFFFA4300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.r[8] = n.r[4] & 0xFF01u64;
                n.r[1] = 0xFFFFFFFFFFFF0000u64;
                n.r[1] = n.r[1] | 0xFFu64;
                n.r[9] = n.r[9] & n.r[1];
                n.r[9] = n.r[9] | n.r[8];
                n.cop0_w32(12, n.r[9] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802224D0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[17] as u32);
                n.r[31] = 0xFFFFFFFF802224ECu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x80222700; return;
            }
            0x802224EC => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x8022250C;
                } else {
                    cur_pc = 0x802224FC;
                }
            }
            0x802224FC => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x28B0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022252C; return;
                } else {
                    cur_pc = 0x8022250C;
                }
            }
            0x8022250C => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8022252C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80222520; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80222520(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80222520 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8022252Cu64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x80222290; return;
            }
            0x8022252C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x28AC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[9];
                if b_taken {
                    cur_pc = 0x80222550;
                } else {
                    cur_pc = 0x80222540;
                }
            }
            0x80222540 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x28AC), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x8022258C;
                } else {
                    cur_pc = 0x80222550;
                }
            }
            0x80222550 => {
                cyc += 5;
                n.r[17] = 0xFFFFFFFF80220000u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_add(0x28AC)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[17] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    cur_pc = 0x8022258C;
                } else {
                    cur_pc = 0x80222564;
                }
            }
            0x80222564 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[18] != n.r[11];
                if b_taken {
                    cur_pc = 0x8022257C;
                } else {
                    cur_pc = 0x80222570;
                }
            }
            0x80222570 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[17] as u32).wrapping_add(0xC), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x8022258C;
                } else {
                    cur_pc = 0x8022257C;
                }
            }
            0x8022257C => {
                cyc += 4;
                n.r[17] = n.r[18];
                n.r[18] = n.r32((n.r[17] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[18] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80222564; return; }
                    cur_pc = 0x80222564;
                } else {
                    cur_pc = 0x8022258C;
                }
            }
            0x8022258C => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x28B0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[14];
                if b_taken {
                    cur_pc = 0x802225A8;
                } else {
                    cur_pc = 0x802225A0;
                }
            }
            0x802225A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802225A8u64;
                n.cycles = cyc; n.pc = 0x80221758; return;
            }
            0x802225A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802225B0u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x80222720; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802225b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802225B0 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802225D0 => {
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
                    n.cycles = cyc; n.pc = 0x80222678; return;
                } else {
                    cur_pc = 0x80222614;
                }
            }
            0x80222614 => {
                cyc += 10;
                n.cop0_tlb(1);
                n.r[11] = n.cop0_r32(5, cyc);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x2000)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) >> 1) as i32 as i64 as u64;
                n.r[12] = n.r[11] & n.r[4];
                let b_taken = n.r[12] != 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x80222648;
                } else {
                    cur_pc = 0x8022263C;
                }
            }
            0x8022263C => {
                cyc += 3;
                n.r[2] = n.cop0_r32(2, cyc);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8022264C;
                } else {
                    cur_pc = 0x80222648;
                }
            }
            0x80222648 => {
                cyc += 2;
                n.r[2] = n.cop0_r32(3, cyc);
                cur_pc = 0x8022264C;
            }
            0x8022264C => {
                cyc += 3;
                n.r[13] = n.r[2] & 0x2u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80222678; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80222658; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80222658(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80222658 => {
                cyc += 8;
                n.r[1] = 0x3FFF0000u64;
                n.r[1] = n.r[1] | 0xFFC0u64;
                n.r[2] = n.r[2] & n.r[1];
                n.r[2] = ((n.r[2] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = n.r[4] & n.r[11];
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8022267C;
                } else {
                    cur_pc = 0x80222678;
                }
            }
            0x80222678 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x8022267C;
            }
            0x8022267C => {
                cyc += 3;
                n.cop0_w32(10, n.r[8] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80222690 => {
                cyc += 3;
                n.r[2] = n.cop0_r32(13, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802226A0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802226B0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x80222700; return;
            }
            0x802226B0 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802226D8;
                } else {
                    cur_pc = 0x802226C4;
                }
            }
            0x802226C4 => {
                cyc += 5;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802226DC;
                } else {
                    cur_pc = 0x802226D8;
                }
            }
            0x802226D8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                cur_pc = 0x802226DC;
            }
            0x802226DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802226E4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80222720; return;
            }
            0x802226E4 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80222700(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80222700 => {
                cyc += 8;
                n.r[8] = n.cop0_r32(12, cyc);
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[9] = n.r[8] & n.r[1];
                n.cop0_w32(12, n.r[9] as u32, cyc);
                n.r[2] = n.r[8] & 0x1u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80222720 => {
                cyc += 7;
                n.r[8] = n.cop0_r32(12, cyc);
                n.r[8] = n.r[8] | n.r[4];
                n.cop0_w32(12, n.r[8] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

