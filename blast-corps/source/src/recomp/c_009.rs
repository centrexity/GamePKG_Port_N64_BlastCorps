// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801F90F8 {
            if v_pc < 0x801F8848 {
                if v_pc < 0x801F83EC {
                    if v_pc < 0x801F8180 {
                        if v_pc >= 0x801F8000 && v_pc <= 0x801F8088 { f_801f8000(n); }
                        else                         if v_pc >= 0x801F8090 && v_pc <= 0x801F80F8 { f_801f8090(n); }
                        else                         if v_pc >= 0x801F80FC && v_pc <= 0x801F8168 { f_801f80fc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F8180 && v_pc <= 0x801F8210 { f_801f8180(n); }
                        else                         if v_pc >= 0x801F8228 && v_pc <= 0x801F829C { f_801f8228(n); }
                        else                         if v_pc >= 0x801F82BC && v_pc <= 0x801F8354 { f_801f82bc(n); }
                        else                         if v_pc >= 0x801F835C && v_pc <= 0x801F83E8 { f_801f835c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F85DC {
                        if v_pc >= 0x801F83EC && v_pc <= 0x801F8484 { f_801f83ec(n); }
                        else                         if v_pc >= 0x801F848C && v_pc <= 0x801F8510 { f_801f848c(n); }
                        else                         if v_pc >= 0x801F8530 && v_pc <= 0x801F85A8 { f_801f8530(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F85DC && v_pc <= 0x801F8660 { f_801f85dc(n); }
                        else                         if v_pc >= 0x801F866C && v_pc <= 0x801F86FC { f_801f866c(n); }
                        else                         if v_pc >= 0x801F8710 && v_pc <= 0x801F8790 { f_801f8710(n); }
                        else                         if v_pc >= 0x801F87A4 && v_pc <= 0x801F8834 { f_801f87a4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801F8CCC {
                    if v_pc < 0x801F8A54 {
                        if v_pc >= 0x801F8848 && v_pc <= 0x801F88E4 { f_801f8848(n); }
                        else                         if v_pc >= 0x801F88F8 && v_pc <= 0x801F8984 { f_801f88f8(n); }
                        else                         if v_pc >= 0x801F89A4 && v_pc <= 0x801F8A2C { f_801f89a4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F8A54 && v_pc <= 0x801F8AF8 { f_801f8a54(n); }
                        else                         if v_pc >= 0x801F8B00 && v_pc <= 0x801F8B9C { f_801f8b00(n); }
                        else                         if v_pc >= 0x801F8BA8 && v_pc <= 0x801F8C24 { f_801f8ba8(n); }
                        else                         if v_pc >= 0x801F8C34 && v_pc <= 0x801F8CBC { f_801f8c34(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F8ECC {
                        if v_pc >= 0x801F8CCC && v_pc <= 0x801F8D78 { f_801f8ccc(n); }
                        else                         if v_pc >= 0x801F8D80 && v_pc <= 0x801F8DFC { f_801f8d80(n); }
                        else                         if v_pc >= 0x801F8E2C && v_pc <= 0x801F8EA8 { f_801f8e2c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F8ECC && v_pc <= 0x801F8F54 { f_801f8ecc(n); }
                        else                         if v_pc >= 0x801F8F58 && v_pc <= 0x801F8F58 { f_801f8f58(n); }
                        else                         if v_pc >= 0x801F8FBC && v_pc <= 0x801F9060 { f_801f8fbc(n); }
                        else                         if v_pc >= 0x801F9068 && v_pc <= 0x801F90EC { f_801f9068(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801F98B8 {
                if v_pc < 0x801F9530 {
                    if v_pc < 0x801F92F0 {
                        if v_pc >= 0x801F90F8 && v_pc <= 0x801F9184 { f_801f90f8(n); }
                        else                         if v_pc >= 0x801F91A4 && v_pc <= 0x801F9244 { f_801f91a4(n); }
                        else                         if v_pc >= 0x801F9258 && v_pc <= 0x801F92BC { f_801f9258(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F92F0 && v_pc <= 0x801F92F0 { f_801f92f0(n); }
                        else                         if v_pc >= 0x801F9370 && v_pc <= 0x801F9370 { f_801f9370(n); }
                        else                         if v_pc >= 0x801F93F0 && v_pc <= 0x801F9470 { f_801f93f0(n); }
                        else                         if v_pc >= 0x801F9498 && v_pc <= 0x801F94B0 { f_801f9498(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F969C {
                        if v_pc >= 0x801F9530 && v_pc <= 0x801F95B4 { f_801f9530(n); }
                        else                         if v_pc >= 0x801F95C8 && v_pc <= 0x801F9638 { f_801f95c8(n); }
                        else                         if v_pc >= 0x801F9644 && v_pc <= 0x801F9694 { f_801f9644(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F969C && v_pc <= 0x801F9720 { f_801f969c(n); }
                        else                         if v_pc >= 0x801F9730 && v_pc <= 0x801F978C { f_801f9730(n); }
                        else                         if v_pc >= 0x801F97CC && v_pc <= 0x801F97CC { f_801f97cc(n); }
                        else                         if v_pc >= 0x801F9820 && v_pc <= 0x801F9884 { f_801f9820(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801F9C1C {
                    if v_pc < 0x801F9A38 {
                        if v_pc >= 0x801F98B8 && v_pc <= 0x801F98B8 { f_801f98b8(n); }
                        else                         if v_pc >= 0x801F9938 && v_pc <= 0x801F9938 { f_801f9938(n); }
                        else                         if v_pc >= 0x801F99B8 && v_pc <= 0x801F99B8 { f_801f99b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F9A38 && v_pc <= 0x801F9A38 { f_801f9a38(n); }
                        else                         if v_pc >= 0x801F9AB8 && v_pc <= 0x801F9AB8 { f_801f9ab8(n); }
                        else                         if v_pc >= 0x801F9B30 && v_pc <= 0x801F9B30 { f_801f9b30(n); }
                        else                         if v_pc >= 0x801F9B84 && v_pc <= 0x801F9BE8 { f_801f9b84(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F9E1C {
                        if v_pc >= 0x801F9C1C && v_pc <= 0x801F9C1C { f_801f9c1c(n); }
                        else                         if v_pc >= 0x801F9C9C && v_pc <= 0x801F9C9C { f_801f9c9c(n); }
                        else                         if v_pc >= 0x801F9D1C && v_pc <= 0x801F9D1C { f_801f9d1c(n); }
                        else                         if v_pc >= 0x801F9D9C && v_pc <= 0x801F9D9C { f_801f9d9c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F9E1C && v_pc <= 0x801F9E1C { f_801f9e1c(n); }
                        else                         if v_pc >= 0x801F9E9C && v_pc <= 0x801F9F08 { f_801f9e9c(n); }
                        else                         if v_pc >= 0x801F9F34 && v_pc <= 0x801F9FC4 { f_801f9f34(n); }
                        else                         if v_pc >= 0x801F9FD8 && v_pc <= 0x801F9FF8 { f_801f9fd8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801F8000 || nxt > 0x801F9FF8 { return; }
    }
}

pub fn f_801f8000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8000 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x801F801C;
                } else {
                    cur_pc = 0x801F800C;
                }
            }
            0x801F800C => {
                cyc += 4;
                n.r[24] = n.r16((n.r[4] as u32).wrapping_add(0x16)) as u64;
                n.r[25] = n.r16((n.r[5] as u32).wrapping_add(0x16)) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F801C => {
                cyc += 3;
                n.r[8] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x801F8030;
                } else {
                    cur_pc = 0x801F8028;
                }
            }
            0x801F8028 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F8030 => {
                cyc += 3;
                n.r[2] = 0x1u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F803C => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0xC28)) as u64;
                cur_pc = 0x801F8044;
            }
            0x801F8044 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r[14] & 0x2010u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F81A4; return;
                } else {
                    cur_pc = 0x801F8058;
                }
            }
            0x801F8058 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0xC2A)) as u64;
                n.r[25] = n.r[24] & 0x2010u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F81A4; return;
                } else {
                    cur_pc = 0x801F806C;
                }
            }
            0x801F806C => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[10] = n.r[9] & 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8094; return;
                } else {
                    cur_pc = 0x801F8088;
                }
            }
            0x801F8088 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8094; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F8090; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8090(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8090 => {
                cyc += 2;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                cur_pc = 0x801F8094;
            }
            0x801F8094 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[11] = n.r[10] & 0x3u64;
                if b_taken {
                    cur_pc = 0x801F80B0;
                } else {
                    cur_pc = 0x801F80A4;
                }
            }
            0x801F80A4 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x801F80B0;
                } else {
                    cur_pc = 0x801F80AC;
                }
            }
            0x801F80AC => {
                cyc += 2;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                cur_pc = 0x801F80B0;
            }
            0x801F80B0 => {
                cyc += 4;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x5060)) as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F80D0;
                } else {
                    cur_pc = 0x801F80C0;
                }
            }
            0x801F80C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F80C8u64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x801F81B4; return;
            }
            0x801F80C8 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8140; return;
                } else {
                    cur_pc = 0x801F80D0;
                }
            }
            0x801F80D0 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (4i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[25] = n.r[24] & 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F80FC; return;
                } else {
                    cur_pc = 0x801F80F0;
                }
            }
            0x801F80F0 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F80FC; return;
                } else {
                    cur_pc = 0x801F80F8;
                }
            }
            0x801F80F8 => {
                cyc += 2;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F80FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f80fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F80FC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x801F8140;
                } else {
                    cur_pc = 0x801F8104;
                }
            }
            0x801F8104 => {
                cyc += 2;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[8] = n.r[25] & 0x3u64;
                if b_taken {
                    cur_pc = 0x801F8118;
                } else {
                    cur_pc = 0x801F810C;
                }
            }
            0x801F810C => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x801F8118;
                } else {
                    cur_pc = 0x801F8114;
                }
            }
            0x801F8114 => {
                cyc += 2;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                cur_pc = 0x801F8118;
            }
            0x801F8118 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x5060)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F80D0; return;
                } else {
                    cur_pc = 0x801F8130;
                }
            }
            0x801F8130 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F8138u64;
                n.r[4] = n.r[8];
                n.cycles = cyc; n.pc = 0x801F81B4; return;
            }
            0x801F8138 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F80D0; return;
                } else {
                    cur_pc = 0x801F8140;
                }
            }
            0x801F8140 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[10] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8190; return;
                } else {
                    cur_pc = 0x801F8154;
                }
            }
            0x801F8154 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Du64;
                n.r[31] = 0xFFFFFFFF801F8168u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801F8168 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE8), n.r[11] as u8);
                n.r[31] = 0xFFFFFFFF801F8180u64;
                n.r[4] = n.r[11] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x801E8EB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8180(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8180 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F8188u64;
                n.cycles = cyc; n.pc = 0x801F8228; return;
            }
            0x801F8188 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801F81A4;
                } else {
                    cur_pc = 0x801F8190;
                }
            }
            0x801F8190 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xD0u64;
                n.r[31] = 0xFFFFFFFF801F81A4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801F81A4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F81B4 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x57D8)) as i32 as i64 as u64;
                cur_pc = 0x801F81BC;
            }
            0x801F81BC => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.w32(n.r[29] as u32, 0u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x801F8210;
                } else {
                    cur_pc = 0x801F81D0;
                }
            }
            0x801F81D0 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFA7E8)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[15] as u32) as u64;
                let b_taken = n.r[24] == n.r[4];
                if b_taken {
                    cur_pc = 0x801F8210;
                } else {
                    cur_pc = 0x801F81E4;
                }
            }
            0x801F81E4 => {
                cyc += 6;
                n.r[25] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < n.r[9] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32(n.r[29] as u32, n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x801F8210;
                } else {
                    cur_pc = 0x801F81FC;
                }
            }
            0x801F81FC => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x5818)) as u64;
                let b_taken = n.r[10] != n.r[4];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F81E4; return; }
                    cur_pc = 0x801F81E4;
                } else {
                    cur_pc = 0x801F8210;
                }
            }
            0x801F8210 => {
                cyc += 6;
                n.r[11] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = n.r[11] ^ n.r[12];
                let j_tgt = n.r[31] as u32;
                n.r[2] = if 0u64 < n.r[2] { 1 } else { 0 };
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8228(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8228 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x57D8)) as i32 as i64 as u64;
                cur_pc = 0x801F8230;
            }
            0x801F8230 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, 0u32);
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F834C; return;
                } else {
                    cur_pc = 0x801F8240;
                }
            }
            0x801F8240 => {
                cyc += 14;
                n.r[15] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x5818)) as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[10];
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x801F8288;
                } else {
                    cur_pc = 0x801F8278;
                }
            }
            0x801F8278 => {
                cyc += 4;
                n.r[11] = n.r16(n.r[8] as u32) as u64;
                n.r[12] = n.r[11] | 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[8] as u32, n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x801F829C;
                } else {
                    cur_pc = 0x801F8288;
                }
            }
            0x801F8288 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFBu64;
                n.r[14] = n.r16(n.r[13] as u32) as u64;
                n.r[24] = n.r[14] & n.r[1];
                n.w16(n.r[13] as u32, n.r[24] as u16);
                cur_pc = 0x801F829C;
            }
            0x801F829C => {
                cyc += 8;
                n.r[25] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x5818)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AEA)) as u64;
                let b_taken = n.r[15] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F82D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F82BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f82bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F82BC => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = 0x6u64;
                n.w8((n.r[11] as u32).wrapping_add(0x19), n.r[10] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[12] as u32).wrapping_add(0x19)) as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_add(0x18), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x801F832C;
                } else {
                    cur_pc = 0x801F82D8;
                }
            }
            0x801F82D8 => {
                cyc += 8;
                n.r[14] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x5818)) as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[24] != n.r[13];
                if b_taken {
                    cur_pc = 0x801F8314;
                } else {
                    cur_pc = 0x801F82F8;
                }
            }
            0x801F82F8 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = 0x2u64;
                n.w8((n.r[15] as u32).wrapping_add(0x19), n.r[25] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x19)) as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[9] as u32).wrapping_add(0x18), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x801F832C;
                } else {
                    cur_pc = 0x801F8314;
                }
            }
            0x801F8314 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = 0x7u64;
                n.w8((n.r[8] as u32).wrapping_add(0x19), n.r[11] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[12] as u32).wrapping_add(0x19)) as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x18), n.r[14] as u8);
                cur_pc = 0x801F832C;
            }
            0x801F832C => {
                cyc += 8;
                n.r[24] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x57D8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32(n.r[29] as u32, n.r[13] as u32);
                n.r[1] = if n.r[13] < n.r[25] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8240; return;
                } else {
                    cur_pc = 0x801F834C;
                }
            }
            0x801F834C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F8354 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xC50)) as u64;
                n.cycles = cyc; n.pc = 0x801F835C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f835c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F835C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                if b_taken {
                    cur_pc = 0x801F8390;
                } else {
                    cur_pc = 0x801F8370;
                }
            }
            0x801F8370 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFF60)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFF34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F8390u64;
                n.r[7] = 0x117u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F8390 => {
                cyc += 11;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801F83DC;
                } else {
                    cur_pc = 0x801F83BC;
                }
            }
            0x801F83BC => {
                cyc += 6;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[14] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801F83DC;
                } else {
                    cur_pc = 0x801F83D4;
                }
            }
            0x801F83D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801F83E0;
                } else {
                    cur_pc = 0x801F83DC;
                }
            }
            0x801F83DC => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801F83E0;
            }
            0x801F83E0 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F842C; return;
                } else {
                    cur_pc = 0x801F83E8;
                }
            }
            0x801F83E8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.cycles = cyc; n.pc = 0x801F83EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f83ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F83EC => {
                cyc += 16;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x73BC)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4EF0), 0u64 as u16);
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F83EC; return; }
                    cur_pc = 0x801F83EC;
                } else {
                    cur_pc = 0x801F842C;
                }
            }
            0x801F842C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F8440 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                cur_pc = 0x801F8448;
            }
            0x801F8448 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x706C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x2A), 0u64 as u16);
                let b_taken = n.r[25] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8510; return;
                } else {
                    cur_pc = 0x801F8484;
                }
            }
            0x801F8484 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F848Cu64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x80274868; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f848c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F848C => {
                cyc += 18;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x280)) as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x5710)) as u64;
                n.r[25] = 0xFFu64;
                n.r[24] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[15] = 0x18u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[10] = ((n.r[9] as i32) >> 2) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F84DC;
                } else {
                    cur_pc = 0x801F84D4;
                }
            }
            0x801F84D4 => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x801F84DC;
            }
            0x801F84DC => {
                cyc += 9;
                n.r[1] = 0x3F800000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x5830)) as u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[7] = 0x64u64;
                n.r[6] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F8500u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x801F8500 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF801F850Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274AA4; return;
            }
            0x801F850C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                cur_pc = 0x801F8510;
            }
            0x801F8510 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8530(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8530 => {
                cyc += 30;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x54D0), n.r[25] as u32);
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x54CC), n.r[11] as u32);
                n.r[1] = 0x42B40000u64;
                n.r[12] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(14, (n.r[1] as u32).wrapping_sub(0x27DC));
                n.r[31] = 0xFFFFFFFF801F85A8u64;
                n.r[6] = 0x43340000u64;
                n.cycles = cyc; n.pc = 0x801FD6B8; return;
            }
            0x801F85A8 => {
                cyc += 13;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(0, (n.r[1] as u32).wrapping_sub(0x56E4));
                n.r[1] = 0x42B40000u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.fpu_mtc1(12, n.r[1] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(14, (n.r[1] as u32).wrapping_sub(0x27E0));
                n.r[31] = 0xFFFFFFFF801F85DCu64;
                n.r[6] = 0x43340000u64;
                n.cycles = cyc; n.pc = 0x801FD6B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f85dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F85DC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF801F85E8u64;
                n.fpu_swc1(0, (n.r[1] as u32).wrapping_sub(0x56E0));
                n.cycles = cyc; n.pc = 0x801F1568; return;
            }
            0x801F85E8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF801F85F4u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x570C), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x801F2428; return;
            }
            0x801F85F4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF801F8600u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5704), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x801F2000; return;
            }
            0x801F8600 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5700), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                cur_pc = 0x801F860C;
            }
            0x801F860C => {
                cyc += 19;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x56D8), n.r[15] as u32);
                n.r[1] = 0x10000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x7000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[10] as u32);
                n.r[8] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F860C; return; }
                    cur_pc = 0x801F860C;
                } else {
                    cur_pc = 0x801F8658;
                }
            }
            0x801F8658 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F8660u64;
                n.cycles = cyc; n.pc = 0x801F2E20; return;
            }
            0x801F8660 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5708), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.cycles = cyc; n.pc = 0x801F866C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f866c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F866C => {
                cyc += 25;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[12] as u32, n.r[1] as u32);
                n.r[1] = 0x42C80000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x30C));
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.lo;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[7] = 0x3FAA0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[24] as u32);
                n.r[7] = n.r[7] | 0xAAABu64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF807C)) as i32 as i64 as u64;
                n.r[6] = 0x42340000u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF801F86D0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            0x801F86D0 => {
                cyc += 6;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0xFFFFFFFFC2480000u64;
                n.r[7] = 0x0u64;
                n.r[31] = 0xFFFFFFFF801F86E8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            0x801F86E8 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F866C; return; }
                    cur_pc = 0x801F866C;
                } else {
                    cur_pc = 0x801F86FC;
                }
            }
            0x801F86FC => {
                cyc += 5;
                n.r[9] = 0x6u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B6C), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF801F8710u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F885C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8710(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8710 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x56FC), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x56F8), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x56DA), n.r[11] as u16);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x56D0), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x56F9), n.r[8] as u8);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x54DF), 0u64 as u8);
                n.fpu_mtc1(10, 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x56FA), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x54D8));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x54C8), 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x54D4), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x310));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x54C0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x314));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x54BC));
                cur_pc = 0x801F8790;
            }
            0x801F8790 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x318));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF801F87A4u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x54B8));
                n.cycles = cyc; n.pc = 0x801FDE50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f87a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F87A4 => {
                cyc += 11;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[12] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE39C)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[6] = 0x4u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF801F87D0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x80272C5C; return;
            }
            0x801F87D0 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x54E0), n.r[2] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                cur_pc = 0x801F87DC;
            }
            0x801F87DC => {
                cyc += 22;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.fpu_lwc1(8, (n.r[15] as u32).wrapping_add(0x10));
                n.r[1] = 0x437A0000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x30));
                n.fpu_lwc1(10, (n.r[15] as u32).wrapping_add(0x14));
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[6] = ((n.r[15] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[7] = ((n.r[15] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF801F8834u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x2C));
                n.cycles = cyc; n.pc = 0x801FD484; return;
            }
            0x801F8834 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < 0x3Cu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F87DC; return; }
                    cur_pc = 0x801F87DC;
                } else {
                    n.cycles = cyc; n.pc = 0x801F8848; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8848(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8848 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x54D2), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F885C => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF801F8870u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80264BA4; return;
            }
            0x801F8870 => {
                cyc += 8;
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[2] as u8);
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7B6C)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = n.r[15] == n.r[24];
                n.w8((n.r[1] as u32).wrapping_sub(0x56FB), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x801F88E4;
                } else {
                    cur_pc = 0x801F8890;
                }
            }
            0x801F8890 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x56DC), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x31C));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.r[1] = 0x6u64;
                let b_taken = n.r[24] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x801F88E4;
                } else {
                    cur_pc = 0x801F88B4;
                }
            }
            0x801F88B4 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F88CC;
                } else {
                    cur_pc = 0x801F88BC;
                }
            }
            0x801F88BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F88C4u64;
                n.r[4] = 0x13u64;
                n.cycles = cyc; n.pc = 0x80261FB0; return;
            }
            0x801F88C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801F88E4;
                } else {
                    cur_pc = 0x801F88CC;
                }
            }
            0x801F88CC => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F88E4;
                } else {
                    cur_pc = 0x801F88DC;
                }
            }
            0x801F88DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F88E4u64;
                n.r[4] = 0xCu64;
                n.cycles = cyc; n.pc = 0x80261FB0; return;
            }
            0x801F88E4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7B6C)) as i32 as i64 as u64;
                n.r[1] = 0x6u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8940; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F88F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f88f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F88F8 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[9] != n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x801F892C;
                } else {
                    cur_pc = 0x801F8908;
                }
            }
            0x801F8908 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F892C;
                } else {
                    cur_pc = 0x801F8910;
                }
            }
            0x801F8910 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Du64;
                n.r[31] = 0xFFFFFFFF801F8924u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801F8924 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801F8940;
                } else {
                    cur_pc = 0x801F892C;
                }
            }
            0x801F892C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x3Fu64;
                n.r[31] = 0xFFFFFFFF801F8940u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801F8940 => {
                cyc += 16;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x56FB)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B6C), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x54CC), n.r[14] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F8980 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x801F8984;
            }
            0x801F8984 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F80), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x20));
                n.r[31] = 0xFFFFFFFF801F89A4u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F7C), 0u32);
                n.cycles = cyc; n.pc = 0x802A5720; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f89a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F89A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F89ACu64;
                n.cycles = cyc; n.pc = 0x8028A3E4; return;
            }
            0x801F89AC => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8A5C; return;
                } else {
                    cur_pc = 0x801F89BC;
                }
            }
            0x801F89BC => {
                cyc += 18;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[15] as u32, n.r[1] as u32);
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x4D2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F88)) as i32 as i64 as u64;
                n.r[6] = 0x2u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.r[24] = n.lo;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F8A04u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            0x801F8A04 => {
                cyc += 10;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[10] = 0x4D2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x54A8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x5498)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF801F8A2Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            0x801F8A2C => {
                cyc += 10;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[11] = 0x4D2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x54A4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x5494)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[31] = 0xFFFFFFFF801F8A54u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8a54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8A54 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x801F8AA4;
                } else {
                    cur_pc = 0x801F8A5C;
                }
            }
            0x801F8A5C => {
                cyc += 18;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[12] as u32, n.r[1] as u32);
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0x4D2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F88)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.r[13] = n.lo;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F8AA4u64;
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80284E54; return;
            }
            0x801F8AA4 => {
                cyc += 15;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[8] = n.r[25] ^ 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7FA4), n.r[8] as u8);
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.r[9] = n.r[8] & 0xFFu64;
                n.multu(n.r[9] as u32, n.r[1] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[10] = n.lo;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F8AE0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x8028A470; return;
            }
            0x801F8AE0 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x54D2)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8B3C; return;
                } else {
                    cur_pc = 0x801F8AF0;
                }
            }
            0x801F8AF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F8AF8u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x801F8AF8 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8BB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F8B00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8b00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8B00 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x56DC)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8BB4; return;
                } else {
                    cur_pc = 0x801F8B14;
                }
            }
            0x801F8B14 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC28)) as u64;
                n.r[24] = n.r[15] & 0x9000u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8BB4; return;
                } else {
                    cur_pc = 0x801F8B28;
                }
            }
            0x801F8B28 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0xC2A)) as u64;
                n.r[8] = n.r[25] & 0x9000u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8BB4; return;
                } else {
                    cur_pc = 0x801F8B3C;
                }
            }
            0x801F8B3C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x56DA)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8BA8; return;
                } else {
                    cur_pc = 0x801F8B4C;
                }
            }
            0x801F8B4C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F8B54u64;
                n.cycles = cyc; n.pc = 0x80260A10; return;
            }
            0x801F8B54 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x1Eu64;
                n.r[31] = 0xFFFFFFFF801F8B68u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801F8B68 => {
                cyc += 8;
                n.r[10] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x56DC), n.r[10] as u16);
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x56FB)) as u64;
                n.r[31] = 0xFFFFFFFF801F8B88u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2DC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801F8B88 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x56FB)) as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF801F8B9Cu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7424), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x801ECB18; return;
            }
            0x801F8B9C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x54D2), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8BB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F8BA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8ba8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8BA8 => {
                cyc += 4;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x54D2), n.r[12] as u8);
                cur_pc = 0x801F8BB4;
            }
            0x801F8BB4 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC28)) as u64;
                n.r[14] = n.r[13] & 0x4000u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8C34; return;
                } else {
                    cur_pc = 0x801F8BC8;
                }
            }
            0x801F8BC8 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC2A)) as u64;
                n.r[24] = n.r[15] & 0x4000u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8C34; return;
                } else {
                    cur_pc = 0x801F8BDC;
                }
            }
            0x801F8BDC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F8BE4u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x801F8BE4 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8C34; return;
                } else {
                    cur_pc = 0x801F8BEC;
                }
            }
            0x801F8BEC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x56DC)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8C34; return;
                } else {
                    cur_pc = 0x801F8C00;
                }
            }
            0x801F8C00 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A87), 0u64 as u8);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xDEu64;
                n.r[31] = 0xFFFFFFFF801F8C18u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801F8C18 => {
                cyc += 3;
                n.r[4] = 0x40000000u64;
                n.r[31] = 0xFFFFFFFF801F8C24u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x801F8C24 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x56FB)) as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7424), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x801F8C34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8c34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8C34 => {
                cyc += 14;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC2C)) as i8 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0xC2D)) as i8 as i64 as u64;
                n.multu(n.r[9] as u32, n.r[9] as u32);
                n.r[10] = n.lo;
                n.multu(n.r[11] as u32, n.r[11] as u32);
                n.r[12] = n.lo;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0x5DCu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x801F8C78;
                } else {
                    cur_pc = 0x801F8C6C;
                }
            }
            0x801F8C6C => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x56D0), n.r[14] as u8);
                cur_pc = 0x801F8C78;
            }
            0x801F8C78 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x801F8CAC;
                } else {
                    cur_pc = 0x801F8C84;
                }
            }
            0x801F8C84 => {
                cyc += 8;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_add(0xC2D)) as i8 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0xC2C)) as i8 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801F8CA4u64;
                n.r[7] = (0u32.wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028BBF4; return;
            }
            0x801F8CA4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(0, (n.r[1] as u32).wrapping_sub(0x1C28));
                cur_pc = 0x801F8CAC;
            }
            0x801F8CAC => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0x5DDu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8D68; return;
                } else {
                    cur_pc = 0x801F8CBC;
                }
            }
            0x801F8CBC => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x56D0)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8D68; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F8CCC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8ccc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8CCC => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x56F9)) as i8 as i64 as u64;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    cur_pc = 0x801F8D68;
                } else {
                    cur_pc = 0x801F8CDC;
                }
            }
            0x801F8CDC => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x54D4)) as i16 as i64 as u64;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F8D68;
                } else {
                    cur_pc = 0x801F8CF0;
                }
            }
            0x801F8CF0 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x56DC)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F8D68;
                } else {
                    cur_pc = 0x801F8D04;
                }
            }
            0x801F8D04 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] != n.r[1];
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    cur_pc = 0x801F8D68;
                } else {
                    cur_pc = 0x801F8D18;
                }
            }
            0x801F8D18 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x56FB)) as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x56D0), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[4] = n.r[8];
                n.r[31] = 0xFFFFFFFF801F8D34u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x56FC), n.r[12] as u8);
                n.cycles = cyc; n.pc = 0x801F885C; return;
            }
            0x801F8D34 => {
                cyc += 11;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x56DA), n.r[13] as u16);
                n.r[1] = 0x3F800000u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x54C8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x54D8));
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x801F8D68;
                } else {
                    cur_pc = 0x801F8D60;
                }
            }
            0x801F8D60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F8D68u64;
                n.r[4] = n.r[14];
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x801F8D68 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF80220000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_sub(0x56DC)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8D88; return;
                } else {
                    cur_pc = 0x801F8D78;
                }
            }
            0x801F8D78 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8E2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F8D80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8d80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8D80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8EEC; return;
                } else {
                    cur_pc = 0x801F8D88;
                }
            }
            0x801F8D88 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x54DF)) as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801F8DB0;
                } else {
                    cur_pc = 0x801F8DA0;
                }
            }
            0x801F8DA0 => {
                cyc += 4;
                n.r[25] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x54DF), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x801F8DC4;
                } else {
                    cur_pc = 0x801F8DB0;
                }
            }
            0x801F8DB0 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x54DF)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x54DF), n.r[11] as u8);
                cur_pc = 0x801F8DC4;
            }
            0x801F8DC4 => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.r[1] = 0x43480000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(1, 10, 6, 8);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_add(0x320));
                n.fpu_s(33, 16, 10, 0);
                n.fpu_d(62, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8F40; return;
                } else {
                    cur_pc = 0x801F8DFC;
                }
            }
            0x801F8DFC => {
                cyc += 12;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x56DC), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x328));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x54DC), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8F40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F8E2C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8e2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8E2C => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.r[1] = 0x42480000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x54DF)) as u64;
                n.fpu_s(1, 10, 6, 8);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0xFFFFFFE7)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x56E8));
                if b_taken {
                    cur_pc = 0x801F8E64;
                } else {
                    cur_pc = 0x801F8E58;
                }
            }
            0x801F8E58 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x54DF), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x801F8E78;
                } else {
                    cur_pc = 0x801F8E64;
                }
            }
            0x801F8E64 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x54DF)) as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFE7)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x54DF), n.r[15] as u8);
                cur_pc = 0x801F8E78;
            }
            0x801F8E78 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x54D4)) as i16 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    cur_pc = 0x801F8E94;
                } else {
                    cur_pc = 0x801F8E8C;
                }
            }
            0x801F8E8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x54D4), 0u64 as u16);
                if b_taken {
                    cur_pc = 0x801F8EA8;
                } else {
                    cur_pc = 0x801F8E94;
                }
            }
            0x801F8E94 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x54D4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x54D4), n.r[11] as u16);
                cur_pc = 0x801F8EA8;
            }
            0x801F8EA8 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x56E8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_add(0x330));
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(62, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8F40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F8ECC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8ecc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8ECC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF801F8ED8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80299FE8; return;
            }
            0x801F8ED8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[2] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[3] as u32);
                if b_taken {
                    cur_pc = 0x801F8F40;
                } else {
                    cur_pc = 0x801F8EEC;
                }
            }
            0x801F8EEC => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x56DA)) as u64;
                n.r[10] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = n.r[12] != 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x54DF), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x801F8F40;
                } else {
                    cur_pc = 0x801F8F04;
                }
            }
            0x801F8F04 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x54D4)) as i16 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x801F8F2C;
                } else {
                    cur_pc = 0x801F8F1C;
                }
            }
            0x801F8F1C => {
                cyc += 4;
                n.r[14] = 0xFFu64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x54D4), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x801F8F40;
                } else {
                    cur_pc = 0x801F8F2C;
                }
            }
            0x801F8F2C => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x54D4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x54D4), n.r[24] as u16);
                cur_pc = 0x801F8F40;
            }
            0x801F8F40 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7B6C)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[25] == n.r[1];
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F8F58; return;
                } else {
                    cur_pc = 0x801F8F54;
                }
            }
            0x801F8F54 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x54DF), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x801F8F58; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8f58(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8F58 => {
                cyc += 25;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x56F4));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x56F0));
                n.fpu_s(13, 8, 6, 0);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x338));
                n.fpu_s(13, 16, 10, 0);
                n.r[11] = n.fpu_mfc1(8);
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFA914)) as i32 as i64 as u64;
                n.r[12] = n.fpu_mfc1(16);
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[7] = 0xFFFFFFFF80220000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFA910)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFA90C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFA91C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFA920)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.w16((n.r[29] as u32).wrapping_add(0x46), n.r[11] as u16);
                n.r[31] = 0xFFFFFFFF801F8FBCu64;
                n.w16((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x801FD484; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f8fbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F8FBC => {
                cyc += 33;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x56F4));
                n.fpu_mtc1(6, n.r[13] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x44)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_w(32, 8, 6);
                n.fpu_mtc1(18, n.r[14] as u32);
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x56FB)) as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.fpu_w(32, 6, 18);
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.fpu_s(1, 10, 4, 8);
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[6] = 0x43340000u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x56CC));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x56F0));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(1, 4, 16, 6);
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x56C8));
                n.fpu_lwc1(8, (n.r[9] as u32).wrapping_add(0x14));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x54A0));
                n.fpu_lwc1(10, (n.r[9] as u32).wrapping_add(0x10));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(6, 12, 8, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x549C));
                cur_pc = 0x801F903C;
            }
            0x801F903C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF801F9048u64;
                n.fpu_lwc1(14, (n.r[1] as u32).wrapping_sub(0x56E4));
                n.cycles = cyc; n.pc = 0x801FD6B8; return;
            }
            0x801F9048 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.fpu_s(6, 20, 0, 0);
                n.r[10] = ((n.r[11] as u32) >> 2) as i32 as i64 as u64;
                n.r[1] = if n.r[10] < 0x1F4u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F9068; return;
                } else {
                    cur_pc = 0x801F9060;
                }
            }
            0x801F9060 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1F4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F9074; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F9068; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9068(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9068 => {
                cyc += 4;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[16] as u32) >> 2) as i32 as i64 as u64;
                n.r[16] = n.r[12];
                cur_pc = 0x801F9074;
            }
            0x801F9074 => {
                cyc += 3;
                n.fpu_mtc1(18, n.r[16] as u32);
                let b_taken = (n.r[16] as i64) >= 0;
                n.fpu_w(32, 16, 18);
                if b_taken {
                    cur_pc = 0x801F9090;
                } else {
                    cur_pc = 0x801F9080;
                }
            }
            0x801F9080 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 6);
                cur_pc = 0x801F9090;
            }
            0x801F9090 => {
                cyc += 12;
                n.fpu_s(2, 4, 16, 20);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x33C));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[6] = 0x43340000u64;
                n.fpu_s(3, 8, 4, 10);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x56CC));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_sub(0x549C));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[31] = 0xFFFFFFFF801F90C0u64;
                n.fpu_lwc1(14, (n.r[1] as u32).wrapping_sub(0x56E0));
                n.cycles = cyc; n.pc = 0x801FD6B8; return;
            }
            0x801F90C0 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.fpu_s(6, 20, 0, 0);
                n.r[13] = ((n.r[8] as u32) >> 2) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0x1F4u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801F90E0;
                } else {
                    cur_pc = 0x801F90D8;
                }
            }
            0x801F90D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1F4u64;
                if b_taken {
                    cur_pc = 0x801F90EC;
                } else {
                    cur_pc = 0x801F90E0;
                }
            }
            0x801F90E0 => {
                cyc += 4;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[16] as u32) >> 2) as i32 as i64 as u64;
                n.r[16] = n.r[14];
                cur_pc = 0x801F90EC;
            }
            0x801F90EC => {
                cyc += 3;
                n.fpu_mtc1(18, n.r[16] as u32);
                let b_taken = (n.r[16] as i64) >= 0;
                n.fpu_w(32, 6, 18);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F9108; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F90F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f90f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F90F8 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 6, 6, 16);
                cur_pc = 0x801F9108;
            }
            0x801F9108 => {
                cyc += 23;
                n.fpu_s(2, 4, 6, 20);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x340));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8078)) as i32 as i64 as u64;
                n.fpu_s(3, 8, 4, 10);
                n.r[4] = ((n.r[15] as u32).wrapping_add(0x48B0)) as i32 as i64 as u64;
                n.r[5] = n.r[15];
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x56C8));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x56E4));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x56CC));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(1, 6, 18, 16);
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_sub(0x56E4));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x56E0));
                n.fpu_s(1, 10, 4, 8);
                n.r[31] = 0xFFFFFFFF801F9164u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x56E0));
                n.cycles = cyc; n.pc = 0x801F9258; return;
            }
            0x801F9164 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5498), n.r[2] as u32);
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFAB58)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x5498)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F9184u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F9820; return;
            }
            0x801F9184 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5494), n.r[2] as u32);
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFAB5C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x5494)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F91A4u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F9B84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f91a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F91A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F91ACu64;
                n.cycles = cyc; n.pc = 0x801FD748; return;
            }
            0x801F91AC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801F91F4;
                } else {
                    cur_pc = 0x801F91C0;
                }
            }
            0x801F91C0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5180)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF801F91D4u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x801F91D4 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[9] as u32);
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F91C0; return; }
                    cur_pc = 0x801F91C0;
                } else {
                    cur_pc = 0x801F91F4;
                }
            }
            0x801F91F4 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.r[8] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801F9244;
                } else {
                    cur_pc = 0x801F9214;
                }
            }
            0x801F9214 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F921Cu64;
                n.cycles = cyc; n.pc = 0x802A57AC; return;
            }
            0x801F921C => {
                cyc += 10;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F7C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F80)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F9214; return; }
                    cur_pc = 0x801F9214;
                } else {
                    cur_pc = 0x801F9244;
                }
            }
            0x801F9244 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x20));
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9258(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9258 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.r[24] = n.r[24] | 0x6u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[10] = n.r[10] | 0x806u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF801F92BCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x801F92BC => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x406u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF801F92F0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f92f0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F92F0 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[10] = 0x6000000u64;
                n.r[12] = 0x1000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[8] = 0x1000000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFF100000u64;
                n.r[12] = n.r[12] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F9370; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9370(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9370 => {
                cyc += 33;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7FB0)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.r[12] = 0x300000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[8] = 0x10000u64;
                n.r[8] = n.r[8] | 0x1u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF64F0000u64;
                n.r[12] = n.r[12] | 0xC3BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.cycles = cyc; n.pc = 0x801F93F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f93f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F93F0 => {
                cyc += 33;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.r[12] = n.r[12] | 0x1701u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[15] = 0x800000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBA000000u64;
                n.r[8] = n.r[8] | 0x602u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = 0x80u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                cur_pc = 0x801F9470;
            }
            0x801F9470 => {
                cyc += 10;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F9498u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FE5D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9498(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9498 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F94A8u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F3450; return;
            }
            0x801F94A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F94B0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x80259450; return;
            }
            0x801F94B0 => {
                cyc += 33;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x54D4)) as i16 as i64 as u64;
                n.r[1] = 0x9u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x56F8)) as u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[12] = 0x18u64;
                n.r[14] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.r[14] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[15] as u32);
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = 0x1Cu64;
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) >> 1) as i32 as i64 as u64;
                n.r[9] = 0xA0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[9] = 0xFFu64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x12)) as i32 as i64 as u64;
                n.r[11] = 0xFFu64;
                n.r[10] = 0xFFu64;
                n.r[8] = 0xFFu64;
                n.r[25] = 0x1u64;
                n.r[14] = 0x18u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x801F9530; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9530(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9530 => {
                cyc += 14;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[7] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF801F9568u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x801F9568 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F9578u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8024C404; return;
            }
            0x801F9578 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[2] as u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F9588u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80259C24; return;
            }
            0x801F9588 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80220000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x56F8)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF801F95B4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274868; return;
            }
            0x801F95B4 => {
                cyc += 6;
                n.r[25] = 0xDAu64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xBC), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), 0u32);
                n.cycles = cyc; n.pc = 0x801F95C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f95c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F95C8 => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << (n.r[10] as u32 & 31)) as i32 as i64 as u64;
                n.r[12] = n.r[9] & n.r[13];
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F970C; return;
                } else {
                    cur_pc = 0x801F95E8;
                }
            }
            0x801F95E8 => {
                cyc += 4;
                n.r[24] = n.r8(n.r[8] as u32) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x801F9618;
                } else {
                    cur_pc = 0x801F95F8;
                }
            }
            0x801F95F8 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x54D0)) as i32 as i64 as u64;
                n.r[25] = 0x1u64;
                n.r[11] = ((n.r[25] as u32) << (n.r[10] as u32 & 31)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = n.r[15] & n.r[11];
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F970C; return;
                } else {
                    cur_pc = 0x801F9618;
                }
            }
            0x801F9618 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x1CB0)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F970C; return;
                } else {
                    cur_pc = 0x801F9638;
                }
            }
            0x801F9638 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F969C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F9644; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9644(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9644 => {
                cyc += 20;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x54D4)) as i16 as i64 as u64;
                n.r[1] = 0x6u64;
                n.r[15] = 0xFFu64;
                n.r[11] = ((n.r[15] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[1] = 0x3F500000u64;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x5710)) as u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[9] = n.lo;
                n.r[12] = 0x16u64;
                n.r[6] = ((n.r[12] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[5] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F9694u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x801F9694 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F9700; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F969C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f969c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F969C => {
                cyc += 24;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x54D4)) as i16 as i64 as u64;
                n.r[25] = 0xFFu64;
                n.r[1] = 0x6u64;
                n.r[6] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.div(n.r[6] as i32, n.r[1] as i32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[1] = 0x3F500000u64;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x5710)) as u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[13] = n.lo;
                n.r[6] = n.r[13];
                n.r[11] = ((n.r[15] as u32).wrapping_add(0xFFFFFFD4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[11] as u32);
                n.r[7] = n.r[11];
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xF6)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F96FCu64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x801F96FC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[2] as u32);
                cur_pc = 0x801F9700;
            }
            0x801F9700 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[9] = n.r[12] ^ 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[9] as u32);
                cur_pc = 0x801F970C;
            }
            0x801F970C => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (19i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F9730; return;
                } else {
                    cur_pc = 0x801F9720;
                }
            }
            0x801F9720 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (41i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F95C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F9730; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9730(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9730 => {
                cyc += 13;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x56F8)) as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xA0u64;
                n.r[31] = 0xFFFFFFFF801F9764u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B498; return;
            }
            0x801F9764 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x56F8)) as u64;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F978Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x27EC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B300; return;
            }
            0x801F978C => {
                cyc += 16;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8C84)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[9] as u32);
                n.fpu_lwc1(16, n.r[10] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 8);
                n.fpu_s(2, 18, 10, 16);
                n.fpu_s(13, 4, 18, 0);
                n.r[24] = n.fpu_mfc1(4);
                n.multu(n.r[2] as u32, n.r[24] as u32);
                n.r[25] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF801F97CCu64;
                n.cycles = cyc; n.pc = 0x80274AA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f97cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F97CC => {
                cyc += 21;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as i32) >> 3) as i64 as u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9820(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9820 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[15] as u32);
                n.r[24] = n.r[24] | 0x6u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[10] = n.r[10] | 0x806u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF801F9884u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x801F9884 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x406u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF801F98B8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f98b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F98B8 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = 0x6000000u64;
                n.r[12] = 0x1000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0x1000000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFF100000u64;
                n.r[12] = n.r[12] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[7] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x801F9938; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9938(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9938 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFE000000u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7FB0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFA907)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB9000000u64;
                n.r[11] = n.r[11] | 0x31Du64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = 0x500000u64;
                n.r[13] = n.r[13] | 0x7048u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x801F99B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f99b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F99B8 => {
                cyc += 33;
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB4000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = 0x1030000u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x7F84)) as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = 0x1010000u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x801F9A38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9a38(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9A38 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = 0x1020000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = 0x1000000u64;
                n.r[10] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x801F9AB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9ab8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9AB8 => {
                cyc += 30;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x380)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x1C28)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F9B30u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FA180; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9b30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9B30 => {
                cyc += 21;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as i32) >> 3) as i64 as u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9b84(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9B84 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.r[24] = n.r[24] | 0x6u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBC000000u64;
                n.r[10] = n.r[10] | 0x806u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF801F9BE8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x801F9BE8 => {
                cyc += 13;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBC000000u64;
                n.r[24] = n.r[24] | 0x406u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF801F9C1Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F94)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9c1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9C1C => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = 0x6000000u64;
                n.r[12] = 0x1000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = 0x1000000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFF100000u64;
                n.r[12] = n.r[12] | 0x13Fu64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[7] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x801F9C9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9c9c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9C9C => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFE000000u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7FB0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFB9000000u64;
                n.r[14] = n.r[14] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA8)) as i32 as i64 as u64;
                n.r[8] = 0x500000u64;
                n.r[8] = n.r[8] | 0x4240u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBB000000u64;
                n.r[12] = n.r[12] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x801F9D1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9d1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9D1C => {
                cyc += 33;
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80000000u64;
                n.r[15] = n.r[15] | 0x8000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFCFF0000u64;
                n.r[24] = n.r[24] | 0x97FFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x54DF)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFF2C0000u64;
                n.r[11] = n.r[10] & 0xFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0xFE7Fu64;
                n.r[11] = 0xFFFFFFFFB4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x801F9D9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9d9c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9D9C => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = 0x1030000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x7F84)) as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = 0x1010000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = 0x1020000u64;
                n.cycles = cyc; n.pc = 0x801F9E1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9e1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9E1C => {
                cyc += 33;
                n.r[11] = n.r[11] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = 0x1000000u64;
                n.r[15] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x40u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F9E9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9e9c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9E9C => {
                cyc += 25;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x380)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x56FB)) as u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_sub(0x56FC)) as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F9F00u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FC5B8; return;
            }
            0x801F9F00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F9F08u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                n.cycles = cyc; n.pc = 0x801FDE98; return;
            }
            0x801F9F08 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[1] = 0x20000u64;
                n.r[1] = n.r[1] | 0x1498u64;
                n.multu(n.r[14] as u32, n.r[1] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F9F34u64;
                n.cycles = cyc; n.pc = 0x80274BF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9f34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9F34 => {
                cyc += 23;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE9000000u64;
                n.r[14] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x5D9C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA154; return;
                } else {
                    cur_pc = 0x801F9F90;
                }
            }
            0x801F9F90 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0xC28)) as u64;
                n.r[11] = n.r[10] & 0x800u64;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    cur_pc = 0x801F9FC4;
                } else {
                    cur_pc = 0x801F9FA4;
                }
            }
            0x801F9FA4 => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x54C0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x348));
                n.fpu_s(33, 6, 4, 0);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_d(0, 10, 6, 8);
                n.fpu_d(32, 16, 10, 0);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x54C0));
                cur_pc = 0x801F9FC4;
            }
            0x801F9FC4 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0xC28)) as u64;
                n.r[13] = n.r[12] & 0x400u64;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F9FF8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F9FD8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f9fd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F9FD8 => {
                cyc += 9;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x54C0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_add(0x350));
                n.fpu_s(33, 4, 18, 0);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_d(1, 8, 4, 6);
                n.fpu_d(32, 10, 8, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x54C0));
                cur_pc = 0x801F9FF8;
            }
            0x801F9FF8 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC28)) as u64;
                n.r[24] = n.r[15] & 0xC00u64;
                let b_taken = n.r[24] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA02C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FA00C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

