// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80266FAC {
            if v_pc < 0x80266794 {
                if v_pc < 0x802663B4 {
                    if v_pc < 0x802661EC {
                        if v_pc >= 0x80266020 && v_pc <= 0x802660A0 { f_80266020(n); }
                        else                         if v_pc >= 0x802660A8 && v_pc <= 0x80266128 { f_802660a8(n); }
                        else                         if v_pc >= 0x80266144 && v_pc <= 0x802661D8 { f_80266144(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802661EC && v_pc <= 0x80266248 { f_802661ec(n); }
                        else                         if v_pc >= 0x8026625C && v_pc <= 0x802662A0 { f_8026625c(n); }
                        else                         if v_pc >= 0x802662A4 && v_pc <= 0x80266320 { f_802662a4(n); }
                        else                         if v_pc >= 0x80266334 && v_pc <= 0x80266334 { f_80266334(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80266578 {
                        if v_pc >= 0x802663B4 && v_pc <= 0x802663B4 { f_802663b4(n); }
                        else                         if v_pc >= 0x80266434 && v_pc <= 0x802664C4 { f_80266434(n); }
                        else                         if v_pc >= 0x802664D0 && v_pc <= 0x8026654C { f_802664d0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80266578 && v_pc <= 0x8026660C { f_80266578(n); }
                        else                         if v_pc >= 0x80266618 && v_pc <= 0x80266620 { f_80266618(n); }
                        else                         if v_pc >= 0x802666A0 && v_pc <= 0x802666A0 { f_802666a0(n); }
                        else                         if v_pc >= 0x80266720 && v_pc <= 0x80266790 { f_80266720(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80266B40 {
                    if v_pc < 0x8026693C {
                        if v_pc >= 0x80266794 && v_pc <= 0x80266810 { f_80266794(n); }
                        else                         if v_pc >= 0x80266814 && v_pc <= 0x80266890 { f_80266814(n); }
                        else                         if v_pc >= 0x80266894 && v_pc <= 0x802668BC { f_80266894(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026693C && v_pc <= 0x802669A8 { f_8026693c(n); }
                        else                         if v_pc >= 0x802669D0 && v_pc <= 0x80266A50 { f_802669d0(n); }
                        else                         if v_pc >= 0x80266A78 && v_pc <= 0x80266AA4 { f_80266a78(n); }
                        else                         if v_pc >= 0x80266AA8 && v_pc <= 0x80266B30 { f_80266aa8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80266DCC {
                        if v_pc >= 0x80266B40 && v_pc <= 0x80266BD8 { f_80266b40(n); }
                        else                         if v_pc >= 0x80266BE8 && v_pc <= 0x80266C7C { f_80266be8(n); }
                        else                         if v_pc >= 0x80266C8C && v_pc <= 0x80266D18 { f_80266c8c(n); }
                        else                         if v_pc >= 0x80266D28 && v_pc <= 0x80266DBC { f_80266d28(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80266DCC && v_pc <= 0x80266E28 { f_80266dcc(n); }
                        else                         if v_pc >= 0x80266E30 && v_pc <= 0x80266E30 { f_80266e30(n); }
                        else                         if v_pc >= 0x80266EB0 && v_pc <= 0x80266EB0 { f_80266eb0(n); }
                        else                         if v_pc >= 0x80266F30 && v_pc <= 0x80266FA0 { f_80266f30(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x80267784 {
                if v_pc < 0x80267398 {
                    if v_pc < 0x8026712C {
                        if v_pc >= 0x80266FAC && v_pc <= 0x80267004 { f_80266fac(n); }
                        else                         if v_pc >= 0x8026702C && v_pc <= 0x80267084 { f_8026702c(n); }
                        else                         if v_pc >= 0x802670AC && v_pc <= 0x80267104 { f_802670ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026712C && v_pc <= 0x802671AC { f_8026712c(n); }
                        else                         if v_pc >= 0x802671C8 && v_pc <= 0x8026721C { f_802671c8(n); }
                        else                         if v_pc >= 0x80267270 && v_pc <= 0x80267270 { f_80267270(n); }
                        else                         if v_pc >= 0x802672F0 && v_pc <= 0x80267370 { f_802672f0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80267534 {
                        if v_pc >= 0x80267398 && v_pc <= 0x80267418 { f_80267398(n); }
                        else                         if v_pc >= 0x8026741C && v_pc <= 0x8026744C { f_8026741c(n); }
                        else                         if v_pc >= 0x802674B4 && v_pc <= 0x802674B4 { f_802674b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80267534 && v_pc <= 0x802675C8 { f_80267534(n); }
                        else                         if v_pc >= 0x802675D4 && v_pc <= 0x8026766C { f_802675d4(n); }
                        else                         if v_pc >= 0x80267674 && v_pc <= 0x802676E4 { f_80267674(n); }
                        else                         if v_pc >= 0x802676EC && v_pc <= 0x80267770 { f_802676ec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80267BF0 {
                    if v_pc < 0x8026795C {
                        if v_pc >= 0x80267784 && v_pc <= 0x80267820 { f_80267784(n); }
                        else                         if v_pc >= 0x80267828 && v_pc <= 0x802678A0 { f_80267828(n); }
                        else                         if v_pc >= 0x802678D0 && v_pc <= 0x80267958 { f_802678d0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026795C && v_pc <= 0x802679E4 { f_8026795c(n); }
                        else                         if v_pc >= 0x802679FC && v_pc <= 0x80267A8C { f_802679fc(n); }
                        else                         if v_pc >= 0x80267A9C && v_pc <= 0x80267B44 { f_80267a9c(n); }
                        else                         if v_pc >= 0x80267B4C && v_pc <= 0x80267BC0 { f_80267b4c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80267DE4 {
                        if v_pc >= 0x80267BF0 && v_pc <= 0x80267C6C { f_80267bf0(n); }
                        else                         if v_pc >= 0x80267C74 && v_pc <= 0x80267CF8 { f_80267c74(n); }
                        else                         if v_pc >= 0x80267D04 && v_pc <= 0x80267D7C { f_80267d04(n); }
                        else                         if v_pc >= 0x80267DAC && v_pc <= 0x80267DC4 { f_80267dac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80267DE4 && v_pc <= 0x80267DE4 { f_80267de4(n); }
                        else                         if v_pc >= 0x80267E64 && v_pc <= 0x80267EE4 { f_80267e64(n); }
                        else                         if v_pc >= 0x80267F08 && v_pc <= 0x80267FAC { f_80267f08(n); }
                        else                         if v_pc >= 0x80267FBC && v_pc <= 0x80267FE0 { f_80267fbc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80266020 || nxt > 0x80267FE0 { return; }
    }
}

pub fn f_80266020(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266020 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80266044;
                } else {
                    cur_pc = 0x80266038;
                }
            }
            0x80266038 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                cur_pc = 0x80266044;
            }
            0x80266044 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80266064;
                } else {
                    cur_pc = 0x80266058;
                }
            }
            0x80266058 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[8] as u32);
                cur_pc = 0x80266064;
            }
            0x80266064 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80265FC8; return;
                } else {
                    cur_pc = 0x80266078;
                }
            }
            0x80266078 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802661D8; return;
                } else {
                    cur_pc = 0x80266088;
                }
            }
            0x80266088 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802660A0;
                } else {
                    cur_pc = 0x80266094;
                }
            }
            0x80266094 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802660A8; return;
                } else {
                    cur_pc = 0x802660A0;
                }
            }
            0x802660A0 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802660A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802660a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802660A8 => {
                cyc += 31;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0x2u64;
                n.r[12] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCF8), n.r[12] as u32);
                n.r[9] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[25] = 0x258u64;
                n.r[11] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCF4), n.r[11] as u32);
                n.r[15] = n.r16((n.r[24] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0x1u64;
                n.r[14] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FD0), n.r[14] as u32);
                n.w8((n.r[24] as u32).wrapping_add(0x15), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FC8), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xCD4), n.r[8] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                cur_pc = 0x80266120;
            }
            0x80266120 => {
                cyc += 3;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x80266128;
            }
            0x80266128 => {
                cyc += 7;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_sub(0xCF4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0xCF8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80266144u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FC4), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266144 => {
                cyc += 7;
                n.r[12] = ((n.r[2] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = 0x88B8u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x8000u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[1] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026616C;
                } else {
                    cur_pc = 0x80266160;
                }
            }
            0x80266160 => {
                cyc += 3;
                n.r[15] = 0x7FFFu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802661A0;
                } else {
                    cur_pc = 0x8026616C;
                }
            }
            0x8026616C => {
                cyc += 9;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_sub(0xCF4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0xCF8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80266190u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A610; return;
            }
            0x80266190 => {
                cyc += 5;
                n.r[14] = ((n.r[2] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = 0x88B8u64;
                n.r[24] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                cur_pc = 0x802661A0;
            }
            0x802661A0 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (4001i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802661D8;
                } else {
                    cur_pc = 0x802661B0;
                }
            }
            0x802661B0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x25u64;
                n.r[31] = 0xFFFFFFFF802661C4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802661C4 => {
                cyc += 5;
                n.r[16] = n.r[2];
                n.r[4] = n.r[16];
                n.r[5] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802661D8u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            0x802661D8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802661ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802661EC => {
                cyc += 23;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x924)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x91C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCF8), n.r[14] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0xCF4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FBC), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FB8), n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xCD4), n.r[8] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0x7D0u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FC8), n.r[9] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80266248 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x69B8));
                n.fpu_s(33, 6, 4, 0);
                n.cycles = cyc; n.pc = 0x8026625C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026625c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026625C => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFE90)) as i32 as i64 as u64;
                n.fpu_d(1, 10, 6, 8);
                n.w32((n.r[29] as u32).wrapping_add(0x170), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x170)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.fpu_d(32, 16, 10, 0);
                n.w32((n.r[29] as u32).wrapping_add(0x174), n.r[5] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(16);
                n.w32((n.r[29] as u32).wrapping_add(0x168), 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF802662A0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x802662A0 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x160), 0u32);
                n.cycles = cyc; n.pc = 0x802662A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802662a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802662A4 => {
                cyc += 31;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF9FB0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.fpu_mtc1(4, n.r[10] as u32);
                n.fpu_mtc1(6, n.r[11] as u32);
                n.fpu_mtc1(8, n.r[12] as u32);
                n.fpu_w(32, 4, 4);
                n.r[9] = ((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.fpu_w(32, 6, 6);
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 8);
                n.r[6] = n.fpu_mfc1(6);
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(4);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[7] = n.fpu_mfc1(8);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF80266320u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x10C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            0x80266320 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x160)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x160), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802662A4; return; }
                    cur_pc = 0x802662A4;
                } else {
                    n.cycles = cyc; n.pc = 0x80266334; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266334(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266334 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB6000000u64;
                n.r[24] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[25] as u32);
                n.w32(n.r[10] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB7000000u64;
                n.r[15] = 0x205u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.r[14] = n.r[14] | 0x1402u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFB9000000u64;
                n.r[24] = n.r[24] | 0x31Du64;
                n.cycles = cyc; n.pc = 0x802663B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802663b4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802663B4 => {
                cyc += 33;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[9] = 0x500000u64;
                n.r[9] = n.r[9] | 0x4A50u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFC120000u64;
                n.r[15] = n.r[15] | 0x1824u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFF330000u64;
                n.r[8] = n.r[8] | 0xFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBB000000u64;
                n.r[9] = n.r[9] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80266434; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266434(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266434 => {
                cyc += 12;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[11] as u32);
                n.w32(n.r[12] as u32, n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x164), 0u32);
                cur_pc = 0x80266460;
            }
            0x80266460 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80266480u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80267614; return;
            }
            0x80266480 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266958; return;
                } else {
                    cur_pc = 0x80266488;
                }
            }
            0x80266488 => {
                cyc += 11;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0x15)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802664D0; return;
                } else {
                    cur_pc = 0x802664B4;
                }
            }
            0x802664B4 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802664D0; return;
                } else {
                    cur_pc = 0x802664BC;
                }
            }
            0x802664BC => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266958; return;
                } else {
                    cur_pc = 0x802664C4;
                }
            }
            0x802664C4 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x1C)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266958; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802664D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802664d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802664D0 => {
                cyc += 21;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x14)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x14), n.r[24] as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x14)) as u64;
                n.r[1] = if (n.r[14] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026654C;
                } else {
                    cur_pc = 0x80266524;
                }
            }
            0x80266524 => {
                cyc += 11;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x13)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x13), n.r[25] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D74), 0u64 as u8);
                cur_pc = 0x8026654C;
            }
            0x8026654C => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[9] as u32).wrapping_add(0x13)) as u64;
                n.r[1] = if (n.r[14] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026657C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80266578; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266578(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266578 => {
                cyc += 2;
                n.w8((n.r[9] as u32).wrapping_add(0x13), 0u64 as u8);
                cur_pc = 0x8026657C;
            }
            0x8026657C => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x7D73)) as u64;
                n.r[1] = if n.r[13] < 0x6u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266618; return;
                } else {
                    cur_pc = 0x802665A4;
                }
            }
            0x802665A4 => {
                cyc += 6;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[1] as u32).wrapping_sub(0x69B0)) as i32 as i64 as u64;
                let j_tgt = n.r[13] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802665BC => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFA4F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266618; return;
                } else {
                    cur_pc = 0x802665CC;
                }
            }
            0x802665CC => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFA9F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266618; return;
                } else {
                    cur_pc = 0x802665DC;
                }
            }
            0x802665DC => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFAEF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266618; return;
                } else {
                    cur_pc = 0x802665EC;
                }
            }
            0x802665EC => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFB3F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266618; return;
                } else {
                    cur_pc = 0x802665FC;
                }
            }
            0x802665FC => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFB8F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266618; return;
                } else {
                    cur_pc = 0x8026660C;
                }
            }
            0x8026660C => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBDF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80266618; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266618(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266618 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80266620u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x80266620 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x150), n.r[2] as u32);
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[15] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFD100000u64;
                n.r[13] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9FB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[8] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[24] = 0x7080000u64;
                n.r[24] = n.r[24] | 0x200u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE6000000u64;
                n.r[6] = 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802666A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802666a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802666A0 => {
                cyc += 33;
                n.w32(n.r[10] as u32, n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[8] = 0x7270000u64;
                n.r[8] = n.r[8] | 0xF19Au64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[12] as u32);
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF5100000u64;
                n.r[24] = n.r[24] | 0xA00u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[11] = 0x80000u64;
                n.r[11] = n.r[11] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x80266720; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266720(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266720 => {
                cyc += 28;
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[13] = 0x40000u64;
                n.r[13] = n.r[13] | 0xC07Cu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[9] as u32);
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80266790u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1900)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A5CC; return;
            }
            0x80266790 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x15C), 0u32);
                n.cycles = cyc; n.pc = 0x80266794; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266794(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266794 => {
                cyc += 32;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x7D60)) as i16 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[9] as u32);
                n.fpu_lwc1(18, (n.r[13] as u32).wrapping_add(0xFC));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 10);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 4, 16, 18);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[8] = n.fpu_mfc1(6);
                n.w16((n.r[9] as u32).wrapping_add(0x1900), n.r[8] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x80266810;
            }
            0x80266810 => {
                cyc += 2;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80266814; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266814(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266814 => {
                cyc += 32;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0x7D62)) as i16 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[10] as u32);
                n.fpu_lwc1(16, (n.r[11] as u32).wrapping_add(0xEC));
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 8);
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_s(0, 18, 10, 16);
                n.fpu_s(13, 4, 18, 0);
                n.r[12] = n.fpu_mfc1(4);
                n.w16((n.r[10] as u32).wrapping_add(0x1902), n.r[12] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x7D64)) as i16 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[14] as u32);
                n.fpu_lwc1(10, (n.r[9] as u32).wrapping_add(0xDC));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                cur_pc = 0x80266890;
            }
            0x80266890 => {
                cyc += 2;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80266894; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266894(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266894 => {
                cyc += 10;
                n.fpu_s(0, 16, 8, 10);
                n.fpu_s(13, 18, 16, 0);
                n.r[25] = n.fpu_mfc1(18);
                n.w16((n.r[14] as u32).wrapping_add(0x1904), n.r[25] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x15C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266794; return;
                } else {
                    cur_pc = 0x802668BC;
                }
            }
            0x802668BC => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[8] = 0x4300000u64;
                n.r[8] = n.r[8] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[12] as u32);
                n.w32(n.r[10] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = 0x2000000u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1900)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x168), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[10] as u32);
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = 0xA14u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[8] = 0x141Eu64;
                n.cycles = cyc; n.pc = 0x8026693C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026693c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026693C => {
                cyc += 8;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                cur_pc = 0x80266958;
            }
            0x80266958 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x164), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266460; return;
                } else {
                    cur_pc = 0x8026696C;
                }
            }
            0x8026696C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x164), 0u32);
                cur_pc = 0x80266970;
            }
            0x80266970 => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x15)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x802669A8;
                } else {
                    cur_pc = 0x8026699C;
                }
            }
            0x8026699C => {
                cyc += 3;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0x1C)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802669D0; return;
                } else {
                    cur_pc = 0x802669A8;
                }
            }
            0x802669A8 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x5u64;
                n.r[10] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x7D75)) as u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802671C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802669D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802669d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802669D0 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802669F0u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80267614; return;
            }
            0x802669F0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802671C8; return;
                } else {
                    cur_pc = 0x802669F8;
                }
            }
            0x802669F8 => {
                cyc += 22;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[12] as u32).wrapping_add(0x14)) as u64;
                n.r[10] = n.r8((n.r[12] as u32).wrapping_add(0x1C)) as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x14), n.r[11] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[24] as u32).wrapping_add(0x14)) as u64;
                n.r[1] = if (n.r[13] as i64) < (11i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266A78; return;
                } else {
                    cur_pc = 0x80266A50;
                }
            }
            0x80266A50 => {
                cyc += 11;
                n.r[9] = n.r8((n.r[24] as u32).wrapping_add(0x13)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x13), n.r[8] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7D74), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x80266A78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266a78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266A78 => {
                cyc += 11;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[14] as u32).wrapping_add(0x13)) as u64;
                n.r[1] = if (n.r[13] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266AA8; return;
                } else {
                    cur_pc = 0x80266AA4;
                }
            }
            0x80266AA4 => {
                cyc += 2;
                n.w8((n.r[14] as u32).wrapping_add(0x13), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x80266AA8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266aa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266AA8 => {
                cyc += 32;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x4414));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x6998));
                n.fpu_s(33, 6, 4, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(1, 10, 6, 8);
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x6990));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.fpu_d(3, 18, 10, 16);
                n.r[8] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7D60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x13)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x14F), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[29] as u32).wrapping_add(0x15A), n.r[11] as u8);
                n.r[12] = n.r16((n.r[10] as u32).wrapping_add(0x18)) as i16 as i64 as u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x6988));
                n.fpu_mtc1(8, n.r[12] as u32);
                n.fpu_w(33, 10, 8);
                n.fpu_d(2, 6, 18, 4);
                n.fpu_d(1, 16, 10, 6);
                n.fpu_d(13, 18, 16, 0);
                n.r[25] = n.fpu_mfc1(18);
                n.r[13] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                cur_pc = 0x80266B24;
            }
            0x80266B24 => {
                cyc += 2;
                n.r[14] = ((n.r[13] as i32) >> 16) as i64 as u64;
                cur_pc = 0x80266B28;
            }
            0x80266B28 => {
                cyc += 2;
                let b_taken = (n.r[14] as i64) >= 0;
                n.w16((n.r[29] as u32).wrapping_add(0xDA), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266B40; return;
                } else {
                    cur_pc = 0x80266B30;
                }
            }
            0x80266B30 => {
                cyc += 5;
                n.r[9] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xDA), n.r[24] as u16);
                n.cycles = cyc; n.pc = 0x80266B40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266b40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266B40 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0xDA)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (3072i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266BF4; return;
                } else {
                    cur_pc = 0x80266B50;
                }
            }
            0x80266B50 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x15A)) as u64;
                n.r[1] = if n.r[10] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266BF4; return;
                } else {
                    cur_pc = 0x80266B60;
                }
            }
            0x80266B60 => {
                cyc += 6;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[1] as u32).wrapping_sub(0x6980)) as i32 as i64 as u64;
                let j_tgt = n.r[10] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80266B78 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFEAF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266BF4; return;
                } else {
                    cur_pc = 0x80266B88;
                }
            }
            0x80266B88 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFEFF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266BF4; return;
                } else {
                    cur_pc = 0x80266B98;
                }
            }
            0x80266B98 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFF4F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266BF4; return;
                } else {
                    cur_pc = 0x80266BA8;
                }
            }
            0x80266BA8 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF9F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266BF4; return;
                } else {
                    cur_pc = 0x80266BB8;
                }
            }
            0x80266BB8 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFFEF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266BF4; return;
                } else {
                    cur_pc = 0x80266BC8;
                }
            }
            0x80266BC8 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x3F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266BF4; return;
                } else {
                    cur_pc = 0x80266BD8;
                }
            }
            0x80266BD8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266BF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80266BE8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266be8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266BE8 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xDF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[24] as u32);
                cur_pc = 0x80266BF4;
            }
            0x80266BF4 => {
                cyc += 4;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0xDA)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (2048i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[11] as i64) < (3072i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266CB8; return;
                } else {
                    cur_pc = 0x80266C04;
                }
            }
            0x80266C04 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266CB8; return;
                } else {
                    cur_pc = 0x80266C0C;
                }
            }
            0x80266C0C => {
                cyc += 6;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x15A)) as u64;
                n.r[10] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x14F), n.r[10] as u8);
                n.r[1] = if n.r[12] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266CB8; return;
                } else {
                    cur_pc = 0x80266C24;
                }
            }
            0x80266C24 => {
                cyc += 6;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[1] as u32).wrapping_sub(0x6960)) as i32 as i64 as u64;
                let j_tgt = n.r[12] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80266C3C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x12F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266CB8; return;
                } else {
                    cur_pc = 0x80266C4C;
                }
            }
            0x80266C4C => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x17F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266CB8; return;
                } else {
                    cur_pc = 0x80266C5C;
                }
            }
            0x80266C5C => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1CF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266CB8; return;
                } else {
                    cur_pc = 0x80266C6C;
                }
            }
            0x80266C6C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x21F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266CB8; return;
                } else {
                    cur_pc = 0x80266C7C;
                }
            }
            0x80266C7C => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x26F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266CB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80266C8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266c8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266C8C => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2BF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80266CB8;
                } else {
                    cur_pc = 0x80266C9C;
                }
            }
            0x80266C9C => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x30F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80266CB8;
                } else {
                    cur_pc = 0x80266CAC;
                }
            }
            0x80266CAC => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x35F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[11] as u32);
                cur_pc = 0x80266CB8;
            }
            0x80266CB8 => {
                cyc += 4;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0xDA)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (1024i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[10] as i64) < (2048i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266D74; return;
                } else {
                    cur_pc = 0x80266CC8;
                }
            }
            0x80266CC8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266D74; return;
                } else {
                    cur_pc = 0x80266CD0;
                }
            }
            0x80266CD0 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x15A)) as u64;
                n.r[1] = if n.r[12] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266D74; return;
                } else {
                    cur_pc = 0x80266CE0;
                }
            }
            0x80266CE0 => {
                cyc += 6;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[1] as u32).wrapping_sub(0x6940)) as i32 as i64 as u64;
                let j_tgt = n.r[12] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80266CF8 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC2F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266D74; return;
                } else {
                    cur_pc = 0x80266D08;
                }
            }
            0x80266D08 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC7F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266D74; return;
                } else {
                    cur_pc = 0x80266D18;
                }
            }
            0x80266D18 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFCCF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266D74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80266D28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266d28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266D28 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFD1F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80266D74;
                } else {
                    cur_pc = 0x80266D38;
                }
            }
            0x80266D38 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD6F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80266D74;
                } else {
                    cur_pc = 0x80266D48;
                }
            }
            0x80266D48 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDBF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80266D74;
                } else {
                    cur_pc = 0x80266D58;
                }
            }
            0x80266D58 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFE0F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80266D74;
                } else {
                    cur_pc = 0x80266D68;
                }
            }
            0x80266D68 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE5F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[11] as u32);
                cur_pc = 0x80266D74;
            }
            0x80266D74 => {
                cyc += 4;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0xDA)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (1024i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266E28; return;
                } else {
                    cur_pc = 0x80266D84;
                }
            }
            0x80266D84 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x15A)) as u64;
                n.r[1] = if n.r[12] < 0x8u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266E28; return;
                } else {
                    cur_pc = 0x80266D94;
                }
            }
            0x80266D94 => {
                cyc += 6;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[1] as u32).wrapping_sub(0x6920)) as i32 as i64 as u64;
                let j_tgt = n.r[12] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80266DAC => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x12F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266E28; return;
                } else {
                    cur_pc = 0x80266DBC;
                }
            }
            0x80266DBC => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x17F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266E28; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80266DCC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266dcc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266DCC => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1CF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80266E28;
                } else {
                    cur_pc = 0x80266DDC;
                }
            }
            0x80266DDC => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x21F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80266E28;
                } else {
                    cur_pc = 0x80266DEC;
                }
            }
            0x80266DEC => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x26F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80266E28;
                } else {
                    cur_pc = 0x80266DFC;
                }
            }
            0x80266DFC => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2BF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x80266E28;
                } else {
                    cur_pc = 0x80266E0C;
                }
            }
            0x80266E0C => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x30F0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80266E28;
                } else {
                    cur_pc = 0x80266E1C;
                }
            }
            0x80266E1C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x35F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[11] as u32);
                cur_pc = 0x80266E28;
            }
            0x80266E28 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80266E30u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266e30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266E30 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x150), n.r[2] as u32);
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[12] as u32);
                n.w32(n.r[13] as u32, n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFD100000u64;
                n.r[13] = 0xFFFFFFFFF5100000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9FB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[9] as u32);
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[25] = 0x7080000u64;
                n.r[25] = n.r[25] | 0x200u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE6000000u64;
                n.r[6] = 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80266EB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266eb0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266EB0 => {
                cyc += 33;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[9] = 0x7270000u64;
                n.r[9] = n.r[9] | 0xF19Au64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5100000u64;
                n.r[25] = n.r[25] | 0xA00u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[8] = 0x80000u64;
                n.r[8] = n.r[8] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x80266F30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266f30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266F30 => {
                cyc += 28;
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[14] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x40000u64;
                n.r[13] = n.r[13] | 0xC07Cu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[10] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80266FA0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1900)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A5CC; return;
            }
            0x80266FA0 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x14F)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267000; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80266FAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80266fac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80266FAC => {
                cyc += 22;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[11] = 0x260u64;
                n.r[15] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x1908), n.r[11] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x1918), 0u64 as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x1928), 0u64 as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x1938), n.r[11] as u16);
                cur_pc = 0x80267000;
            }
            0x80267000 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x15C), 0u32);
                cur_pc = 0x80267004;
            }
            0x80267004 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x7D60)) as i16 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026702C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026702c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026702C => {
                cyc += 22;
                n.fpu_mtc1(4, n.r[24] as u32);
                n.fpu_lwc1(10, (n.r[9] as u32).wrapping_add(0xFC));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 4);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.fpu_s(0, 6, 8, 10);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.fpu_s(13, 16, 6, 0);
                n.r[14] = n.fpu_mfc1(16);
                n.w16((n.r[24] as u32).wrapping_add(0x1900), n.r[14] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x80267080;
            }
            0x80267080 => {
                cyc += 2;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80267084;
            }
            0x80267084 => {
                cyc += 11;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x7D62)) as i16 as i64 as u64;
                n.r[10] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_lwc1(8, (n.r[25] as u32).wrapping_add(0xEC));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.fpu_w(32, 4, 18);
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802670AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802670ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802670AC => {
                cyc += 22;
                n.fpu_s(0, 10, 4, 8);
                n.fpu_s(13, 6, 10, 0);
                n.r[8] = n.fpu_mfc1(6);
                n.w16((n.r[13] as u32).wrapping_add(0x1902), n.r[8] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x7D64)) as i16 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[12] as u32);
                n.fpu_lwc1(4, (n.r[24] as u32).wrapping_add(0xDC));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 16);
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                cur_pc = 0x80267100;
            }
            0x80267100 => {
                cyc += 2;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80267104;
            }
            0x80267104 => {
                cyc += 10;
                n.fpu_s(0, 8, 18, 4);
                n.fpu_s(13, 10, 8, 0);
                n.r[15] = n.fpu_mfc1(10);
                n.w16((n.r[12] as u32).wrapping_add(0x1904), n.r[15] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x15C), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267004; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026712C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026712c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026712C => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[14] = 0x4300000u64;
                n.r[14] = n.r[14] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[8] as u32);
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = 0x2000000u64;
                n.r[10] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x1900)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x168), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[13] as u32);
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = 0xA14u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[14] = 0x141Eu64;
                cur_pc = 0x802671AC;
            }
            0x802671AC => {
                cyc += 8;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802671C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802671c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802671C8 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x164), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80266970; return;
                } else {
                    cur_pc = 0x802671DC;
                }
            }
            0x802671DC => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0xCD2)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802675D4; return;
                } else {
                    cur_pc = 0x802671EC;
                }
            }
            0x802671EC => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x164), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x15B), 0u64 as u8);
                cur_pc = 0x802671F4;
            }
            0x802671F4 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x3u64;
                n.r[11] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x7D75)) as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802675AC; return;
                } else {
                    cur_pc = 0x8026721C;
                }
            }
            0x8026721C => {
                cyc += 21;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x15B), n.r[9] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[14] as u32);
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFD100000u64;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9FF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF80267270u64;
                n.w32(n.r[24] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267270(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267270 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF5100000u64;
                n.r[10] = 0x7080000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x200u64;
                n.r[24] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF3000000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[15] = 0x7270000u64;
                n.r[15] = n.r[15] | 0xF19Au64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[11] as u32);
                n.w32(n.r[9] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9FB0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[6] = 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802672F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802672f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802672F0 => {
                cyc += 33;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[13] as u32);
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5100000u64;
                n.r[10] = n.r[10] | 0xA00u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[12] = 0x80000u64;
                n.r[12] = n.r[12] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = 0x40000u64;
                n.r[13] = n.r[13] | 0xC07Cu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x80267370;
            }
            0x80267370 => {
                cyc += 10;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[9] as u32);
                n.w32(n.r[14] as u32, n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267398u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1900)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026A5CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267398(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267398 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x15C), 0u32);
                cur_pc = 0x8026739C;
            }
            0x8026739C => {
                cyc += 32;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[9] as u32).wrapping_add(0xFC));
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 16, 6, 0);
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.fpu_mfc1(16);
                n.w16((n.r[12] as u32).wrapping_add(0x1900), n.r[14] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[8] as u32).wrapping_add(0xEC));
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 4, 18, 0);
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = n.fpu_mfc1(4);
                n.w16((n.r[12] as u32).wrapping_add(0x1902), n.r[11] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x80267418;
            }
            0x80267418 => {
                cyc += 2;
                n.fpu_lwc1(8, (n.r[13] as u32).wrapping_add(0xDC));
                n.cycles = cyc; n.pc = 0x8026741C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026741c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026741C => {
                cyc += 12;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 10, 8, 0);
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.fpu_mfc1(10);
                n.w16((n.r[12] as u32).wrapping_add(0x1904), n.r[24] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x15C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026739C; return;
                } else {
                    cur_pc = 0x8026744C;
                }
            }
            0x8026744C => {
                cyc += 26;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0xCF0)) as i32 as i64 as u64;
                n.r[1] = 0x42000000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[25] as u32);
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0xCEC)) as i32 as i64 as u64;
                n.fpu_w(32, 16, 6);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0xCE8)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[10] as u32);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x174)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 16, 18);
                n.fpu_mtc1(18, n.r[9] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x200)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 8);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(3, 16, 10, 6);
                n.r[5] = n.fpu_mfc1(4);
                n.fpu_w(32, 4, 18);
                n.fpu_s(3, 10, 4, 8);
                n.r[6] = n.fpu_mfc1(16);
                n.r[7] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF802674B4u64;
                n.cycles = cyc; n.pc = 0x802D4F68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802674b4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802674B4 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[15] = 0x1040000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = 0x2000000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x200)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[9] = 0x4300000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[10] as u32);
                n.w32(n.r[14] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = 0x2000000u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1900)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.cycles = cyc; n.pc = 0x80267534; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267534(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267534 => {
                cyc += 30;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x168), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[14] as u32);
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xA14u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[9] = 0x141Eu64;
                n.r[24] = 0xFFFFFFFFBD000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[13] as u32);
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[15] as u32);
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                if b_taken {
                    cur_pc = 0x802675B8;
                } else {
                    cur_pc = 0x802675AC;
                }
            }
            0x802675AC => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x164), n.r[25] as u32);
                cur_pc = 0x802675B8;
            }
            0x802675B8 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802675D4; return;
                } else {
                    cur_pc = 0x802675C8;
                }
            }
            0x802675C8 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x15B)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802671F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802675D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802675d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802675D4 => {
                cyc += 16;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x16C), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x170)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[8] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x170)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80267614 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), 0u32);
                n.r[14] = n.r8((n.r[4] as u32).wrapping_add(0x12)) as u64;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xB), n.r[14] as u8);
                n.r[24] = n.r16(n.r[15] as u32) as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267694; return;
                } else {
                    cur_pc = 0x8026763C;
                }
            }
            0x8026763C => {
                cyc += 12;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xB)) as u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_add(0x30A8)) as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[5] = n.r[9] ^ n.r[10];
                n.r[5] = if n.r[5] < 0x1u64 { 1 } else { 0 };
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267674; return;
                } else {
                    cur_pc = 0x8026766C;
                }
            }
            0x8026766C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267698; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80267674; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267674(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267674 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803C0000u64;
                n.r[1] = 0xFFFFu64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x30A8)) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026763C; return;
                } else {
                    cur_pc = 0x80267694;
                }
            }
            0x80267694 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80267698;
            }
            0x80267698 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802676A0 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x138), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80270000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[5] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8254)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x802676E4;
                } else {
                    cur_pc = 0x802676D4;
                }
            }
            0x802676D4 => {
                cyc += 5;
                n.r[25] = 0x2E60000u64;
                n.r[25] = n.r[25] | 0x25Cu64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6E3C), n.r[25] as u32);
                cur_pc = 0x802676E4;
            }
            0x802676E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802676ECu64;
                n.r[4] = 0x5622u64;
                n.cycles = cyc; n.pc = 0x802D9A00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802676ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802676EC => {
                cyc += 22;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[1] = 0x42700000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_mtc1(4, n.r[10] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_s(2, 10, 6, 8);
                n.fpu_s(3, 18, 10, 16);
                n.fpu_s(13, 4, 18, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x130));
                n.r[12] = n.fpu_mfc1(4);
                n.fpu_mtc1(6, n.r[12] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x5744), n.r[12] as u32);
                let b_taken = (n.r[12] as i64) >= 0;
                n.fpu_w(32, 8, 6);
                if b_taken {
                    cur_pc = 0x80267754;
                } else {
                    cur_pc = 0x80267744;
                }
            }
            0x80267744 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 8, 8, 10);
                cur_pc = 0x80267754;
            }
            0x80267754 => {
                cyc += 4;
                n.fpu_s(60, 0, 8, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x80267770;
                } else {
                    cur_pc = 0x80267764;
                }
            }
            0x80267764 => {
                cyc += 4;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5744), n.r[13] as u32);
                cur_pc = 0x80267770;
            }
            0x80267770 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x5744)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFu64;
                let b_taken = n.r[15] == 0u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267794; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80267784; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267784(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267784 => {
                cyc += 5;
                n.r[24] = n.r[14] & n.r[1];
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5744), n.r[25] as u32);
                cur_pc = 0x80267794;
            }
            0x80267794 => {
                cyc += 13;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x5744)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5748), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x35)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5740), n.r[10] as u32);
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x1C)) as u64;
                n.r[1] = 0x6u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267828; return;
                } else {
                    cur_pc = 0x802677C8;
                }
            }
            0x802677C8 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x3AFC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x12C), 0u32);
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x108)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x802677DC;
            }
            0x802677DC => {
                cyc += 9;
                n.r[1] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_sub(0xC), n.r[1] as u32);
                n.r[1] = n.r32((n.r[15] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_sub(0x8), n.r[1] as u32);
                n.r[1] = n.r32((n.r[15] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[15] != n.r[25];
                n.w32((n.r[13] as u32).wrapping_sub(0x4), n.r[1] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802677DC; return; }
                    cur_pc = 0x802677DC;
                } else {
                    cur_pc = 0x80267800;
                }
            }
            0x80267800 => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267820u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x238)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6F3C; return;
            }
            0x80267820 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026783C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80267828; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267828(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267828 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x238)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026783Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6F3C; return;
            }
            0x8026783C => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFA318)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFA318)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x134), 0u32);
                cur_pc = 0x80267858;
            }
            0x80267858 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFA318)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267880u64;
                n.r[5] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x80267880 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[13] = 0x200u64;
                n.r[4] = 0u64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802678A0u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802678A0 => {
                cyc += 12;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5CD8), n.r[2] as u32);
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (71i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80267858; return; }
                    cur_pc = 0x80267858;
                } else {
                    n.cycles = cyc; n.pc = 0x802678D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802678d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802678D0 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[14] = 0x200u64;
                n.r[4] = 0u64;
                n.r[6] = n.r32((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802678F0u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802678F0 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), 0u32);
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5CD8), n.r[2] as u32);
                cur_pc = 0x80267910;
            }
            0x80267910 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[13] = 0x55F0u64;
                n.r[4] = 0u64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80267930u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x80267930 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[2] as u32);
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80267910; return; }
                    cur_pc = 0x80267910;
                } else {
                    cur_pc = 0x80267958;
                }
            }
            0x80267958 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x134), 0u32);
                n.cycles = cyc; n.pc = 0x8026795C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026795c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026795C => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[14] = 0x68u64;
                n.r[4] = 0u64;
                n.r[6] = n.r32((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8026797Cu64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x8026797C => {
                cyc += 15;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x5740)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F88), n.r[2] as u32);
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802679B8u64;
                n.r[7] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x802679B8 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F88)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026795C; return; }
                    cur_pc = 0x8026795C;
                } else {
                    cur_pc = 0x802679E4;
                }
            }
            0x802679E4 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(0x200)) as i32 as i64 as u64;
                n.r[5] = ((n.r[24] as u32).wrapping_add(0x218)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802679FCu64;
                n.r[6] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802679fc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802679FC => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(0x1C8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[25] as u32).wrapping_add(0x1E0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267A14u64;
                n.r[6] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x80267A14 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFAE80)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFAE68)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267A2Cu64;
                n.r[6] = 0x48u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x80267A2C => {
                cyc += 14;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF8308)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x2000)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80260000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7A9C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[5] = 0x4u64;
                n.r[7] = 0u64;
                n.r[31] = 0xFFFFFFFF80267A64u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802D42B0; return;
            }
            0x80267A64 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x138)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80267A74 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267A8Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            0x80267A8C => {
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

pub fn f_80267a9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267A9C => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.r[14] = 0x1u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF82F8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5440)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1C8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267AE8u64;
                n.r[7] = 0x2u64;
                n.cycles = cyc; n.pc = 0x80270E50; return;
            }
            0x80267AE8 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1C8)) as i32 as i64 as u64;
                n.r[5] = 0x5u64;
                n.r[31] = 0xFFFFFFFF80267B00u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80267B00 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267CB8; return;
                } else {
                    cur_pc = 0x80267B0C;
                }
            }
            0x80267B0C => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1C8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267B24u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80267B24 => {
                cyc += 4;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267CAC; return;
                } else {
                    cur_pc = 0x80267B34;
                }
            }
            0x80267B34 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x6u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267B54; return;
                } else {
                    cur_pc = 0x80267B3C;
                }
            }
            0x80267B3C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0xAu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267CA0; return;
                } else {
                    cur_pc = 0x80267B44;
                }
            }
            0x80267B44 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267C94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80267B4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267b4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267B4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267CAC; return;
                } else {
                    cur_pc = 0x80267B54;
                }
            }
            0x80267B54 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x56A4)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80267B78;
                } else {
                    cur_pc = 0x80267B64;
                }
            }
            0x80267B64 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5440)) as i32 as i64 as u64;
                n.r[5] = 0x29Eu64;
                n.r[31] = 0xFFFFFFFF80267B78u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80267B78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80267B80u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80267B80 => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x3AF0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FA0), n.r[2] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x7F9C), n.r[3] as u32);
                n.r[1] = 0x3u64;
                n.divu(n.r[8] as u32, n.r[1] as u32);
                n.r[9] = n.hi;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F88)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267BB8u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80267CDC; return;
            }
            0x80267BB8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80267BC0u64;
                n.cycles = cyc; n.pc = 0x802D4AC0; return;
            }
            0x80267BC0 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F98), n.r[2] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x7F94), n.r[3] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FA4), n.r[13] as u32);
                let b_taken = n.r[11] != 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7FA8), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267C10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80267BF0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267bf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267BF0 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x200)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267C08u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80267C08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80267C10u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80267F88; return;
            }
            0x80267C10 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x772A)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80267C2C;
                } else {
                    cur_pc = 0x80267C24;
                }
            }
            0x80267C24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80267C2Cu64;
                n.cycles = cyc; n.pc = 0x802613C8; return;
            }
            0x80267C2C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7728)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80267C44;
                } else {
                    cur_pc = 0x80267C3C;
                }
            }
            0x80267C3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80267C44u64;
                n.cycles = cyc; n.pc = 0x80261068; return;
            }
            0x80267C44 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x7729)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80267C5C;
                } else {
                    cur_pc = 0x80267C54;
                }
            }
            0x80267C54 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80267C5Cu64;
                n.cycles = cyc; n.pc = 0x80261284; return;
            }
            0x80267C5C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x7730)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267C74; return;
                } else {
                    cur_pc = 0x80267C6C;
                }
            }
            0x80267C6C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80267C74u64;
                n.cycles = cyc; n.pc = 0x802611F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267c74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267C74 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x772C)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80267CAC;
                } else {
                    cur_pc = 0x80267C84;
                }
            }
            0x80267C84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80267C8Cu64;
                n.cycles = cyc; n.pc = 0x80261528; return;
            }
            0x80267C8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80267CAC;
                } else {
                    cur_pc = 0x80267C94;
                }
            }
            0x80267C94 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80267CAC;
                } else {
                    cur_pc = 0x80267CA0;
                }
            }
            0x80267CA0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80267CACu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9700)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80267CAC => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267B0C; return;
                } else {
                    cur_pc = 0x80267CB8;
                }
            }
            0x80267CB8 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267CC8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x238)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6F04; return;
            }
            0x80267CC8 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80267CDC => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[31] = 0xFFFFFFFF80267CF8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.cycles = cyc; n.pc = 0x802682A4; return;
            }
            0x80267CF8 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267D04u64;
                n.r[4] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267d04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267D04 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80267D28;
                } else {
                    cur_pc = 0x80267D14;
                }
            }
            0x80267D14 => {
                cyc += 5;
                n.r[5] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[4] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267D28u64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x802D9B60; return;
            }
            0x80267D28 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80267D30u64;
                n.cycles = cyc; n.pc = 0x802D9C10; return;
            }
            0x80267D30 => {
                cyc += 18;
                n.r[25] = ((n.r[2] as u32) >> 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x5744)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF0u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x35)) as i32 as i64 as u64;
                n.r[12] = n.r[11] & n.r[1];
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x5748)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = if n.r[15] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80267D7C;
                } else {
                    cur_pc = 0x80267D78;
                }
            }
            0x80267D78 => {
                cyc += 2;
                n.w16((n.r[14] as u32).wrapping_add(0x4), n.r[24] as u16);
                cur_pc = 0x80267D7C;
            }
            0x80267D7C => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x3AF8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFA8C4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267DACu64;
                n.r[7] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D9D68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267dac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267DAC => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x573C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.r[1] = if (n.r[10] as i64) < (2751i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267DE4; return;
                } else {
                    cur_pc = 0x80267DC4;
                }
            }
            0x80267DC4 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF9758)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF9740)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9714)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267DE4u64;
                n.r[7] = 0x150u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267de4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267DE4 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0x8), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x200)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.w32((n.r[24] as u32).wrapping_add(0x54), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF82F8)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x58), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x50), n.r[10] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x3AF8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[5] = 0x60u64;
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x40), n.r[15] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x3AF8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80267E64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267e64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267E64 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[15] = 0x2u64;
                n.r[25] = 0xFFFFFFFF802E0000u64;
                n.r[10] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as i32) >> 3) as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x44), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x6820)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802E0000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF802E0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x68F0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x6820)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF802E0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x68F0)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x14), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFEB90)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = 0x800u64;
                cur_pc = 0x80267EE4;
            }
            0x80267EE4 => {
                cyc += 9;
                n.w32((n.r[25] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x48), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4C), 0u32);
                n.r[31] = 0xFFFFFFFF80267F08u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267f08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267F08 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267F18u64;
                n.r[5] = n.r32((n.r[12] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x80267F18 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80267F24u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5440)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80270F74; return;
            }
            0x80267F24 => {
                cyc += 5;
                n.r[16] = n.r[2];
                n.r[4] = n.r[16];
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267F38u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80267F38 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x80267F64;
                } else {
                    cur_pc = 0x80267F44;
                }
            }
            0x80267F44 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFF97CC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF978C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9760)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80267F64u64;
                n.r[7] = 0x169u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80267F64 => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x3AF8)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = n.r[11] ^ 0x1u64;
                n.w32((n.r[1] as u32).wrapping_add(0x3AF8), n.r[13] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80267F88 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF80267F98u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802D9C10; return;
            }
            0x80267F98 => {
                cyc += 5;
                n.r[14] = ((n.r[2] as u32) >> 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267FD0; return;
                } else {
                    cur_pc = 0x80267FAC;
                }
            }
            0x80267FAC => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x3C04)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80267FD0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80267FBC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80267fbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80267FBC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80267FC8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF97D4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80267FC8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x3C04), 0u32);
                cur_pc = 0x80267FD0;
            }
            0x80267FD0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80267FE0 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[5] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x5CF4)) as i32 as i64 as u64;
                n.r[8] = n.r[15] & 0x1u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                let b_taken = n.r[14] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802680C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80268024; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

