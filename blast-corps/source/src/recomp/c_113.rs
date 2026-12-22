// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802C903C {
            if v_pc < 0x802C8790 {
                if v_pc < 0x802C83FC {
                    if v_pc < 0x802C824C {
                        if v_pc >= 0x802C8060 && v_pc <= 0x802C8100 { f_802c8060(n); }
                        else                         if v_pc >= 0x802C8108 && v_pc <= 0x802C8150 { f_802c8108(n); }
                        else                         if v_pc >= 0x802C81B8 && v_pc <= 0x802C81CC { f_802c81b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C824C && v_pc <= 0x802C82E4 { f_802c824c(n); }
                        else                         if v_pc >= 0x802C82FC && v_pc <= 0x802C8348 { f_802c82fc(n); }
                        else                         if v_pc >= 0x802C835C && v_pc <= 0x802C83DC { f_802c835c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C858C {
                        if v_pc >= 0x802C83FC && v_pc <= 0x802C8460 { f_802c83fc(n); }
                        else                         if v_pc >= 0x802C8470 && v_pc <= 0x802C84D8 { f_802c8470(n); }
                        else                         if v_pc >= 0x802C84EC && v_pc <= 0x802C856C { f_802c84ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C858C && v_pc <= 0x802C861C { f_802c858c(n); }
                        else                         if v_pc >= 0x802C8630 && v_pc <= 0x802C8668 { f_802c8630(n); }
                        else                         if v_pc >= 0x802C867C && v_pc <= 0x802C86FC { f_802c867c(n); }
                        else                         if v_pc >= 0x802C871C && v_pc <= 0x802C8780 { f_802c871c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802C8BA4 {
                    if v_pc < 0x802C8950 {
                        if v_pc >= 0x802C8790 && v_pc <= 0x802C87F8 { f_802c8790(n); }
                        else                         if v_pc >= 0x802C880C && v_pc <= 0x802C888C { f_802c880c(n); }
                        else                         if v_pc >= 0x802C88AC && v_pc <= 0x802C893C { f_802c88ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C8950 && v_pc <= 0x802C8988 { f_802c8950(n); }
                        else                         if v_pc >= 0x802C899C && v_pc <= 0x802C8A1C { f_802c899c(n); }
                        else                         if v_pc >= 0x802C8A3C && v_pc <= 0x802C8AE0 { f_802c8a3c(n); }
                        else                         if v_pc >= 0x802C8AF0 && v_pc <= 0x802C8B9C { f_802c8af0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C8D90 {
                        if v_pc >= 0x802C8BA4 && v_pc <= 0x802C8C38 { f_802c8ba4(n); }
                        else                         if v_pc >= 0x802C8C40 && v_pc <= 0x802C8CE4 { f_802c8c40(n); }
                        else                         if v_pc >= 0x802C8CE8 && v_pc <= 0x802C8D5C { f_802c8ce8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C8D90 && v_pc <= 0x802C8E3C { f_802c8d90(n); }
                        else                         if v_pc >= 0x802C8E44 && v_pc <= 0x802C8EC8 { f_802c8e44(n); }
                        else                         if v_pc >= 0x802C8EF0 && v_pc <= 0x802C8F18 { f_802c8ef0(n); }
                        else                         if v_pc >= 0x802C8F94 && v_pc <= 0x802C9020 { f_802c8f94(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802C9888 {
                if v_pc < 0x802C94B0 {
                    if v_pc < 0x802C9230 {
                        if v_pc >= 0x802C903C && v_pc <= 0x802C90E4 { f_802c903c(n); }
                        else                         if v_pc >= 0x802C90EC && v_pc <= 0x802C9188 { f_802c90ec(n); }
                        else                         if v_pc >= 0x802C9198 && v_pc <= 0x802C9228 { f_802c9198(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C9230 && v_pc <= 0x802C92AC { f_802c9230(n); }
                        else                         if v_pc >= 0x802C92C0 && v_pc <= 0x802C9354 { f_802c92c0(n); }
                        else                         if v_pc >= 0x802C9360 && v_pc <= 0x802C93FC { f_802c9360(n); }
                        else                         if v_pc >= 0x802C9404 && v_pc <= 0x802C94A0 { f_802c9404(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C9678 {
                        if v_pc >= 0x802C94B0 && v_pc <= 0x802C9540 { f_802c94b0(n); }
                        else                         if v_pc >= 0x802C9548 && v_pc <= 0x802C95EC { f_802c9548(n); }
                        else                         if v_pc >= 0x802C95F4 && v_pc <= 0x802C9668 { f_802c95f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C9678 && v_pc <= 0x802C96E0 { f_802c9678(n); }
                        else                         if v_pc >= 0x802C96EC && v_pc <= 0x802C9754 { f_802c96ec(n); }
                        else                         if v_pc >= 0x802C9770 && v_pc <= 0x802C9804 { f_802c9770(n); }
                        else                         if v_pc >= 0x802C9814 && v_pc <= 0x802C987C { f_802c9814(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802C9C1C {
                    if v_pc < 0x802C9A24 {
                        if v_pc >= 0x802C9888 && v_pc <= 0x802C98F0 { f_802c9888(n); }
                        else                         if v_pc >= 0x802C990C && v_pc <= 0x802C99A0 { f_802c990c(n); }
                        else                         if v_pc >= 0x802C99B0 && v_pc <= 0x802C9A18 { f_802c99b0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C9A24 && v_pc <= 0x802C9A8C { f_802c9a24(n); }
                        else                         if v_pc >= 0x802C9AA8 && v_pc <= 0x802C9B08 { f_802c9aa8(n); }
                        else                         if v_pc >= 0x802C9B30 && v_pc <= 0x802C9B30 { f_802c9b30(n); }
                        else                         if v_pc >= 0x802C9B90 && v_pc <= 0x802C9C10 { f_802c9b90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C9DE0 {
                        if v_pc >= 0x802C9C1C && v_pc <= 0x802C9C1C { f_802c9c1c(n); }
                        else                         if v_pc >= 0x802C9C9C && v_pc <= 0x802C9D2C { f_802c9c9c(n); }
                        else                         if v_pc >= 0x802C9D40 && v_pc <= 0x802C9DCC { f_802c9d40(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C9DE0 && v_pc <= 0x802C9DE0 { f_802c9de0(n); }
                        else                         if v_pc >= 0x802C9E60 && v_pc <= 0x802C9EDC { f_802c9e60(n); }
                        else                         if v_pc >= 0x802C9EEC && v_pc <= 0x802C9F58 { f_802c9eec(n); }
                        else                         if v_pc >= 0x802C9F90 && v_pc <= 0x802C9FF4 { f_802c9f90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802C8060 || nxt > 0x802C9FF4 { return; }
    }
}

pub fn f_802c8060(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8060 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_add(0x7C48), n.r[9] as u8);
                cur_pc = 0x802C8064;
            }
            0x802C8064 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C8074 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8090u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC7DC; return;
            }
            0x802C8090 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C80A0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C80BCu64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC85C; return;
            }
            0x802C80BC => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C80D0 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[1] = 0xBu64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                let b_taken = n.r[11] != n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C8108; return;
                } else {
                    cur_pc = 0x802C80F8;
                }
            }
            0x802C80F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8100u64;
                n.cycles = cyc; n.pc = 0x802C8150; return;
            }
            0x802C8100 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C812C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C8108; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8108(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8108 => {
                cyc += 3;
                n.r[1] = 0x11u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802C8124;
                } else {
                    cur_pc = 0x802C8114;
                }
            }
            0x802C8114 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C811Cu64;
                n.cycles = cyc; n.pc = 0x802C8470; return;
            }
            0x802C811C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C812C;
                } else {
                    cur_pc = 0x802C8124;
                }
            }
            0x802C8124 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C812Cu64;
                n.cycles = cyc; n.pc = 0x802C8790; return;
            }
            0x802C812C => {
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
            0x802C8150 => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF876C)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8778)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF877C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8778)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF877C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0xBu64;
                n.r[31] = 0xFFFFFFFF802C81B8u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c81b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C81B8 => {
                cyc += 5;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8550)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C81CCu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7870), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            0x802C81CC => {
                cyc += 33;
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x5Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFA6u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x5Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFA6u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8748)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF874C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8750)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.cycles = cyc; n.pc = 0x802C824C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c824c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C824C => {
                cyc += 8;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF874C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C826Cu64;
                n.r[24] = 0xBu64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            0x802C826C => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF876C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8778)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFF877C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802C82A8u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802C82A8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C82BCu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C82BC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C82D0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C82D0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C82E4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C82E4 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C82FCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c82fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C82FC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C8310u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C8310 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802C8324u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C8324 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8334u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802C8334 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C8348u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C8348 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802C835Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c835c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C835C => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xBEu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xBEu64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF876C)) as i32 as i64 as u64;
                cur_pc = 0x802C83DC;
            }
            0x802C83DC => {
                cyc += 8;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xBu64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C83FCu64;
                n.r[11] = 0x88B8u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c83fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C83FC => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0xBu64;
                n.r[5] = 0x96u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802C8414u64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802C8414 => {
                cyc += 5;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.r[31] = 0xFFFFFFFF802C8428u64;
                n.r[4] = 0xBu64;
                n.cycles = cyc; n.pc = 0x802C8BB8; return;
            }
            0x802C8428 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF876C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF877C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8778)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8460u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802C8460 => {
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

pub fn f_802c8470(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8470 => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8770)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8780)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8784)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8780)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8784)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x11u64;
                n.r[31] = 0xFFFFFFFF802C84D8u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802C84D8 => {
                cyc += 5;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF85F8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C84ECu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x786F), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c84ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C84EC => {
                cyc += 33;
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x5Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFA6u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x5Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFA6u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8754)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8758)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF875C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802C856C;
            }
            0x802C856C => {
                cyc += 8;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8758)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C858Cu64;
                n.r[24] = 0x11u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c858c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C858C => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8770)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8780)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFF8784)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802C85C8u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802C85C8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C85DCu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C85DC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C85F0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C85F0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C8604u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C8604 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C861Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802C861C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C8630u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8630(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8630 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802C8644u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C8644 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8654u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802C8654 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C8668u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C8668 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802C867Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c867c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C867C => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xBEu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xBEu64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8770)) as i32 as i64 as u64;
                cur_pc = 0x802C86FC;
            }
            0x802C86FC => {
                cyc += 8;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x11u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C871Cu64;
                n.r[11] = 0x88B8u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c871c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C871C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x11u64;
                n.r[5] = 0x96u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802C8734u64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802C8734 => {
                cyc += 5;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.r[31] = 0xFFFFFFFF802C8748u64;
                n.r[4] = 0x11u64;
                n.cycles = cyc; n.pc = 0x802C8BB8; return;
            }
            0x802C8748 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8770)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8784)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8780)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8780u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802C8780 => {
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

pub fn f_802c8790(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8790 => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8774)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8788)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF878C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8788)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF878C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x12u64;
                n.r[31] = 0xFFFFFFFF802C87F8u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802C87F8 => {
                cyc += 5;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF86A0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C880Cu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x786E), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c880c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C880C => {
                cyc += 33;
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x5Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFA6u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x5Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFA6u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8760)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8764)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8768)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802C888C;
            }
            0x802C888C => {
                cyc += 8;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8764)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C88ACu64;
                n.r[24] = 0x12u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c88ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C88AC => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8774)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8788)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFF878C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802C88E8u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802C88E8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C88FCu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C88FC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C8910u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C8910 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C8924u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C8924 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C893Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802C893C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C8950u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8950(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8950 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802C8964u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C8964 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8974u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802C8974 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C8988u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C8988 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802C899Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c899c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C899C => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x8Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xBEu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xBEu64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x1u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8774)) as i32 as i64 as u64;
                cur_pc = 0x802C8A1C;
            }
            0x802C8A1C => {
                cyc += 8;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x12u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8A3Cu64;
                n.r[11] = 0x88B8u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8a3c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8A3C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x12u64;
                n.r[5] = 0x96u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802C8A54u64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802C8A54 => {
                cyc += 5;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.r[31] = 0xFFFFFFFF802C8A68u64;
                n.r[4] = 0x12u64;
                n.cycles = cyc; n.pc = 0x802C8BB8; return;
            }
            0x802C8A68 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8774)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF878C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8788)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8AA0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802C8AA0 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C8AB0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xBB8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x0u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[31] = 0xFFFFFFFF802C8AE0u64;
                n.r[5] = 0x72u64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            0x802C8AE0 => {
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

pub fn f_802c8af0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8AF0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C8B0C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[1] = 0x11u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                if b_taken {
                    cur_pc = 0x802C8B54;
                } else {
                    cur_pc = 0x802C8B20;
                }
            }
            0x802C8B20 => {
                cyc += 3;
                n.r[1] = 0x12u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C8B7C;
                } else {
                    cur_pc = 0x802C8B2C;
                }
            }
            0x802C8B2C => {
                cyc += 8;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8550)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7888)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7884)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8B4Cu64;
                n.r[6] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802C8B4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C8B9C;
                } else {
                    cur_pc = 0x802C8B54;
                }
            }
            0x802C8B54 => {
                cyc += 8;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF85F8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7880)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x787C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8B74u64;
                n.r[6] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802C8B74 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C8B9C;
                } else {
                    cur_pc = 0x802C8B7C;
                }
            }
            0x802C8B7C => {
                cyc += 8;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF86A0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7878)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7874)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8B9Cu64;
                n.r[6] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802C8B9C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8BA4u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8ba4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8BA4 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C8BB8 => {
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
                cur_pc = 0x802C8BE8;
            }
            0x802C8BE8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[1] = 0xBu64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                let b_taken = n.r[4] != n.r[1];
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                if b_taken {
                    cur_pc = 0x802C8C1C;
                } else {
                    cur_pc = 0x802C8C0C;
                }
            }
            0x802C8C0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8C14u64;
                n.cycles = cyc; n.pc = 0x802C8C90; return;
            }
            0x802C8C14 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C8C40; return;
                } else {
                    cur_pc = 0x802C8C1C;
                }
            }
            0x802C8C1C => {
                cyc += 3;
                n.r[1] = 0x11u64;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    cur_pc = 0x802C8C38;
                } else {
                    cur_pc = 0x802C8C28;
                }
            }
            0x802C8C28 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8C30u64;
                n.cycles = cyc; n.pc = 0x802C8FA8; return;
            }
            0x802C8C30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C8C40; return;
                } else {
                    cur_pc = 0x802C8C38;
                }
            }
            0x802C8C38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8C40u64;
                n.cycles = cyc; n.pc = 0x802C92C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8c40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8C40 => {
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
            0x802C8C90 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8550)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8748)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF874C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8CC8u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8750)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802C8CC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8CD0u64;
                n.r[5] = 0x71u64;
                n.cycles = cyc; n.pc = 0x802C4724; return;
            }
            0x802C8CD0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8CD8u64;
                n.cycles = cyc; n.pc = 0x802C9B30; return;
            }
            0x802C8CD8 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C8CE8; return;
                } else {
                    cur_pc = 0x802C8CE4;
                }
            }
            0x802C8CE4 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C8CE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8ce8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8CE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8CF0u64;
                n.r[21] = ((n.r[21] as u32) >> 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802C8CF0 => {
                cyc += 6;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8D08u64;
                n.r[18] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802C8D08 => {
                cyc += 7;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x2328u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8D24u64;
                n.r[23] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802C8D24 => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8D30u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802C8D30 => {
                cyc += 5;
                n.r[1] = 0x43200000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C8D44u64;
                n.r[15] = 0xBu64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802C8D44 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8748)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFF8750)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8D5Cu64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            0x802C8D5C => {
                cyc += 13;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF874C)) as i32 as i64 as u64;
                n.r[25] = 0xA0u64;
                n.r[30] = 0xA0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802C8D90u64;
                n.r[24] = 0xBu64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8d90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8D90 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8778)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF877C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C8DD4;
                } else {
                    cur_pc = 0x802C8DB8;
                }
            }
            0x802C8DB8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802C8DCCu64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C8DCC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C8DE8;
                } else {
                    cur_pc = 0x802C8DD4;
                }
            }
            0x802C8DD4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802C8DE8u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C8DE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8DF0u64;
                n.cycles = cyc; n.pc = 0x802C9624; return;
            }
            0x802C8DF0 => {
                cyc += 17;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8748)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF874C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8750)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x6410)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C8E34u64;
                n.r[24] = 0xBu64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802C8E34 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8E3Cu64;
                n.r[24] = 0xBu64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802C8E3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8E44u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8e44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8E44 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802C8E60u64;
                n.r[24] = 0xBu64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802C8E60 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C8F10; return;
                } else {
                    cur_pc = 0x802C8E70;
                }
            }
            0x802C8E70 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x7870)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C8F18; return;
                } else {
                    cur_pc = 0x802C8E80;
                }
            }
            0x802C8E80 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C8EB0;
                } else {
                    cur_pc = 0x802C8E94;
                }
            }
            0x802C8E94 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF877C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF8778)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C8EC8;
                } else {
                    cur_pc = 0x802C8EB0;
                }
            }
            0x802C8EB0 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8778)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF877C)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802C8EC8;
            }
            0x802C8EC8 => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8748)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF874C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8750)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8EF0u64;
                n.r[8] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A768C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8ef0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8EF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8EF8u64;
                n.cycles = cyc; n.pc = 0x802C95D8; return;
            }
            0x802C8EF8 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802C8F08u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7870), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802C9624; return;
            }
            0x802C8F08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C8F94; return;
                } else {
                    cur_pc = 0x802C8F10;
                }
            }
            0x802C8F10 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7870), 0u64 as u8);
                cur_pc = 0x802C8F18;
            }
            0x802C8F18 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8748)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF874C)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8750)) as i32 as i64 as u64;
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
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802C8F94u64;
                n.r[5] = 0xBu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c8f94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C8F94 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C8FA8 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF85F8)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8754)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8758)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C8FE0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF875C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802C8FE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8FE8u64;
                n.r[5] = 0x71u64;
                n.cycles = cyc; n.pc = 0x802C4724; return;
            }
            0x802C8FE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C8FF0u64;
                n.cycles = cyc; n.pc = 0x802C9B30; return;
            }
            0x802C8FF0 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802C9000;
                } else {
                    cur_pc = 0x802C8FFC;
                }
            }
            0x802C8FFC => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C9000;
            }
            0x802C9000 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C9008u64;
                n.r[21] = ((n.r[21] as u32) >> 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802C9008 => {
                cyc += 6;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9020u64;
                n.r[18] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802C9020 => {
                cyc += 7;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x2328u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C903Cu64;
                n.r[23] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c903c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C903C => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9048u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802C9048 => {
                cyc += 5;
                n.r[1] = 0x43200000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C905Cu64;
                n.r[15] = 0x11u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802C905C => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8754)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFF875C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9074u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            0x802C9074 => {
                cyc += 13;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8758)) as i32 as i64 as u64;
                n.r[25] = 0xA0u64;
                n.r[30] = 0xA0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802C90A8u64;
                n.r[24] = 0x11u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802C90A8 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8780)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8784)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C90EC; return;
                } else {
                    cur_pc = 0x802C90D0;
                }
            }
            0x802C90D0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802C90E4u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C90E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9100; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C90EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c90ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C90EC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802C9100u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C9100 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C9108u64;
                n.cycles = cyc; n.pc = 0x802C97C0; return;
            }
            0x802C9108 => {
                cyc += 17;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8754)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8758)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF875C)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x6410)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C914Cu64;
                n.r[24] = 0x11u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802C914C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C9154u64;
                n.r[24] = 0x11u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802C9154 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C915Cu64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802C915C => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802C9178u64;
                n.r[24] = 0x11u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802C9178 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9228; return;
                } else {
                    cur_pc = 0x802C9188;
                }
            }
            0x802C9188 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x786F)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9230; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C9198; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9198(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9198 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C91C8;
                } else {
                    cur_pc = 0x802C91AC;
                }
            }
            0x802C91AC => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8784)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF8780)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C91E0;
                } else {
                    cur_pc = 0x802C91C8;
                }
            }
            0x802C91C8 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8780)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF8784)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802C91E0;
            }
            0x802C91E0 => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8754)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8758)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF875C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9208u64;
                n.r[8] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A768C; return;
            }
            0x802C9208 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C9210u64;
                n.cycles = cyc; n.pc = 0x802C95D8; return;
            }
            0x802C9210 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802C9220u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x786F), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802C97C0; return;
            }
            0x802C9220 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C92AC; return;
                } else {
                    cur_pc = 0x802C9228;
                }
            }
            0x802C9228 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x786F), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802C9230; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9230(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9230 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8754)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8758)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF875C)) as i32 as i64 as u64;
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
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802C92ACu64;
                n.r[5] = 0x11u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802C92AC => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c92c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C92C0 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF86A0)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8760)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8764)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C92F8u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8768)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802C92F8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C9300u64;
                n.r[5] = 0x71u64;
                n.cycles = cyc; n.pc = 0x802C4724; return;
            }
            0x802C9300 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C9308u64;
                n.cycles = cyc; n.pc = 0x802C9B30; return;
            }
            0x802C9308 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802C9318;
                } else {
                    cur_pc = 0x802C9314;
                }
            }
            0x802C9314 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C9318;
            }
            0x802C9318 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C9320u64;
                n.r[21] = ((n.r[21] as u32) >> 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802C9320 => {
                cyc += 6;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9338u64;
                n.r[18] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802C9338 => {
                cyc += 7;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x2328u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9354u64;
                n.r[23] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802C9354 => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9360u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9360(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9360 => {
                cyc += 5;
                n.r[1] = 0x43200000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C9374u64;
                n.r[15] = 0x12u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802C9374 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8760)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFF8768)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C938Cu64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            0x802C938C => {
                cyc += 13;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8764)) as i32 as i64 as u64;
                n.r[25] = 0xA0u64;
                n.r[30] = 0xA0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802C93C0u64;
                n.r[24] = 0x12u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802C93C0 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8788)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF878C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9404; return;
                } else {
                    cur_pc = 0x802C93E8;
                }
            }
            0x802C93E8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802C93FCu64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C93FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9418; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C9404; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9404(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9404 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802C9418u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C9418 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C9420u64;
                n.cycles = cyc; n.pc = 0x802C995C; return;
            }
            0x802C9420 => {
                cyc += 17;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8760)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8764)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8768)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x6410)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C9464u64;
                n.r[24] = 0x12u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802C9464 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C946Cu64;
                n.r[24] = 0x12u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802C946C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C9474u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802C9474 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802C9490u64;
                n.r[24] = 0x12u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802C9490 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9540; return;
                } else {
                    cur_pc = 0x802C94A0;
                }
            }
            0x802C94A0 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x786E)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9548; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C94B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c94b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C94B0 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C94E0;
                } else {
                    cur_pc = 0x802C94C4;
                }
            }
            0x802C94C4 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF878C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF8788)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C94F8;
                } else {
                    cur_pc = 0x802C94E0;
                }
            }
            0x802C94E0 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8788)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFF878C)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802C94F8;
            }
            0x802C94F8 => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8760)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8764)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8768)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9520u64;
                n.r[8] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A768C; return;
            }
            0x802C9520 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C9528u64;
                n.cycles = cyc; n.pc = 0x802C95D8; return;
            }
            0x802C9528 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802C9538u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x786E), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802C995C; return;
            }
            0x802C9538 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C95C4; return;
                } else {
                    cur_pc = 0x802C9540;
                }
            }
            0x802C9540 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x786E), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802C9548; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9548(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9548 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8760)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8764)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8768)) as i32 as i64 as u64;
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
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802C95C4u64;
                n.r[5] = 0x12u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802C95C4 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C95D8 => {
                cyc += 2;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                cur_pc = 0x802C95DC;
            }
            0x802C95DC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = (n.r[3] as i64) < 0;
                n.r[1] = if (n.r[3] as i64) < (80i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C95FC; return;
                } else {
                    cur_pc = 0x802C95EC;
                }
            }
            0x802C95EC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C960C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C95F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c95f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C95F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = 0x50u64;
                if b_taken {
                    cur_pc = 0x802C960C;
                } else {
                    cur_pc = 0x802C95FC;
                }
            }
            0x802C95FC => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (-79i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802C960C;
                } else {
                    cur_pc = 0x802C9608;
                }
            }
            0x802C9608 => {
                cyc += 2;
                n.r[3] = 0xFFFFFFFFFFFFFFB0u64;
                cur_pc = 0x802C960C;
            }
            0x802C960C => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as i32) >> 1) as i64 as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C9624 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF876C)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C9668;
                } else {
                    cur_pc = 0x802C9654;
                }
            }
            0x802C9654 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8778)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9678; return;
                } else {
                    cur_pc = 0x802C9668;
                }
            }
            0x802C9668 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF877C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C9678; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9678(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9678 => {
                cyc += 17;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8748)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF874C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8750)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16(n.r[23] as u32, 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x4), 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802C96BCu64;
                n.r[23] = 0x88B8u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802C96BC => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C96E0;
                } else {
                    cur_pc = 0x802C96D0;
                }
            }
            0x802C96D0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8778)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C96EC; return;
                } else {
                    cur_pc = 0x802C96E0;
                }
            }
            0x802C96E0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF877C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C96EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c96ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C96EC => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF876C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8748)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF874C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8750)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0xBu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9734u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802C9734 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF876C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9754u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802C9754 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF876C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9770u64;
                n.r[11] = 0xBu64;
                n.cycles = cyc; n.pc = 0x802AABE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9770(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9770 => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF876C)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8748)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8750)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xBu64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7C50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C97B0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029D040; return;
            }
            0x802C97B0 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C97C0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8770)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C9804;
                } else {
                    cur_pc = 0x802C97F0;
                }
            }
            0x802C97F0 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8780)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9814; return;
                } else {
                    cur_pc = 0x802C9804;
                }
            }
            0x802C9804 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8784)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C9814; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9814(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9814 => {
                cyc += 17;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8754)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF8758)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF875C)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16(n.r[23] as u32, 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x4), 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802C9858u64;
                n.r[23] = 0x88B8u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802C9858 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C987C;
                } else {
                    cur_pc = 0x802C986C;
                }
            }
            0x802C986C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8780)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9888; return;
                } else {
                    cur_pc = 0x802C987C;
                }
            }
            0x802C987C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8784)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C9888; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9888(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9888 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8770)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8754)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8758)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF875C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x11u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C98D0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802C98D0 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8770)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C98F0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802C98F0 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8770)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C990Cu64;
                n.r[11] = 0x11u64;
                n.cycles = cyc; n.pc = 0x802AABE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c990c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C990C => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8770)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8754)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF875C)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0x11u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7F50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C994Cu64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029D040; return;
            }
            0x802C994C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C995C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8774)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C99A0;
                } else {
                    cur_pc = 0x802C998C;
                }
            }
            0x802C998C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8788)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C99B0; return;
                } else {
                    cur_pc = 0x802C99A0;
                }
            }
            0x802C99A0 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF878C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C99B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c99b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C99B0 => {
                cyc += 17;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8760)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF8764)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8768)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16(n.r[23] as u32, 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x4), 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802C99F4u64;
                n.r[23] = 0x88B8u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802C99F4 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C9A18;
                } else {
                    cur_pc = 0x802C9A08;
                }
            }
            0x802C9A08 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF8788)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C9A24; return;
                } else {
                    cur_pc = 0x802C9A18;
                }
            }
            0x802C9A18 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF878C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C9A24; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9a24(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9A24 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8774)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8760)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8764)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8768)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x12u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9A6Cu64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802C9A6C => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8774)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9A8Cu64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802C9A8C => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8774)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9AA8u64;
                n.r[11] = 0x12u64;
                n.cycles = cyc; n.pc = 0x802AABE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9aa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9AA8 => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8774)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8760)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8768)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[10] = 0x12u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8250)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9AE8u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029D040; return;
            }
            0x802C9AE8 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C9AF8 => {
                cyc += 5;
                n.r[14] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2680));
                n.fpu_mtc1(0, n.r[14] as u32);
                cur_pc = 0x802C9B08;
            }
            0x802C9B08 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.fpu_w(32, 0, 0);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_s(3, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[19] = n.fpu_mfc1(0);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9b30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9B30 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF0)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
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
                n.r[3] = 0x4u64;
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

pub fn f_802c9b90(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9B90 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8B54)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B58)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8B5C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x700)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x700)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8B58)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF8B5C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0xAu64;
                n.r[31] = 0xFFFFFFFF802C9C10u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802C9C10 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802C9C1Cu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8AA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9c1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9C1C => {
                cyc += 33;
                n.r[9] = 0x104u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.r[9] = 0x140u64;
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFEFCu64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x140u64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.r[9] = 0x104u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFEC0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x12Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.r[9] = 0x154u64;
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFED4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x154u64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.r[9] = 0x12Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFEACu64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B48)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C9C9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9c9c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9C9C => {
                cyc += 21;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7484), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7482), 0u64 as u8);
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8B60)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[9] as u32);
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFF8B4C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9CF0u64;
                n.r[24] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            0x802C9CF0 => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8B54)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFF8B58)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFF8B5C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802C9D2Cu64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802C9D2C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C9D40u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9d40(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9D40 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C9D54u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C9D54 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C9D68u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C9D68 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C9D80u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802C9D80 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C9D94u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C9D94 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802C9DA8u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802C9DA8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9DB8u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802C9DB8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C9DCCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C9DCC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802C9DE0u64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9de0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9DE0 => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF6Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0xB4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0xB4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0xC8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0xC8u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0x104u64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7488), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802C9E60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9e60(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9E60 => {
                cyc += 25;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7485), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7486), 0u64 as u8);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8B76)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8B77)) as i32 as i64 as u64;
                n.r[10] = 0x32u64;
                n.w8(n.r[9] as u32, n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7483), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x748E), 0u64 as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8B54)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xAu64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9EC4u64;
                n.r[11] = 0x3E80u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802C9EC4 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0xAu64;
                n.r[5] = 0x64u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802C9EDCu64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802C9EDC => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9EECu64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802CA4E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9eec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9EEC => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8B54)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8B5C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFF8B58)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C9F24u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802C9F24 => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A6B), n.r[8] as u8);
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
            0x802C9F54 => {
                cyc += 2;
                n.r[28] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802C9F58;
            }
            0x802C9F58 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8AA0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xD48u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x3E8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[31] = 0xFFFFFFFF802C9F90u64;
                n.r[5] = 0x94u64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c9f90(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C9F90 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C9FA4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C9FA4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C9FB8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C9FB8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C9FCCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C9FCC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C9FE0u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C9FE0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802C9FF4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C9FF4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF87A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802CA008u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

