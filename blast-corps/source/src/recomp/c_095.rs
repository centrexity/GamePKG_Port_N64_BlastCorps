// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802A5040 {
            if v_pc < 0x802A489C {
                if v_pc < 0x802A4464 {
                    if v_pc < 0x802A4230 {
                        if v_pc >= 0x802A405C && v_pc <= 0x802A40F4 { f_802a405c(n); }
                        else                         if v_pc >= 0x802A4100 && v_pc <= 0x802A4198 { f_802a4100(n); }
                        else                         if v_pc >= 0x802A419C && v_pc <= 0x802A41B0 { f_802a419c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A4230 && v_pc <= 0x802A4230 { f_802a4230(n); }
                        else                         if v_pc >= 0x802A42B0 && v_pc <= 0x802A42B0 { f_802a42b0(n); }
                        else                         if v_pc >= 0x802A4330 && v_pc <= 0x802A43C4 { f_802a4330(n); }
                        else                         if v_pc >= 0x802A43C8 && v_pc <= 0x802A4418 { f_802a43c8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A4640 {
                        if v_pc >= 0x802A4464 && v_pc <= 0x802A44FC { f_802a4464(n); }
                        else                         if v_pc >= 0x802A4510 && v_pc <= 0x802A458C { f_802a4510(n); }
                        else                         if v_pc >= 0x802A45A4 && v_pc <= 0x802A4638 { f_802a45a4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A4640 && v_pc <= 0x802A46D0 { f_802a4640(n); }
                        else                         if v_pc >= 0x802A46D8 && v_pc <= 0x802A4770 { f_802a46d8(n); }
                        else                         if v_pc >= 0x802A477C && v_pc <= 0x802A47D0 { f_802a477c(n); }
                        else                         if v_pc >= 0x802A47EC && v_pc <= 0x802A4890 { f_802a47ec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802A4C84 {
                    if v_pc < 0x802A4A30 {
                        if v_pc >= 0x802A489C && v_pc <= 0x802A4934 { f_802a489c(n); }
                        else                         if v_pc >= 0x802A493C && v_pc <= 0x802A49A8 { f_802a493c(n); }
                        else                         if v_pc >= 0x802A49AC && v_pc <= 0x802A4A20 { f_802a49ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A4A30 && v_pc <= 0x802A4A54 { f_802a4a30(n); }
                        else                         if v_pc >= 0x802A4AD0 && v_pc <= 0x802A4B48 { f_802a4ad0(n); }
                        else                         if v_pc >= 0x802A4B5C && v_pc <= 0x802A4B5C { f_802a4b5c(n); }
                        else                         if v_pc >= 0x802A4BDC && v_pc <= 0x802A4C7C { f_802a4bdc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A4E24 {
                        if v_pc >= 0x802A4C84 && v_pc <= 0x802A4CAC { f_802a4c84(n); }
                        else                         if v_pc >= 0x802A4CDC && v_pc <= 0x802A4D5C { f_802a4cdc(n); }
                        else                         if v_pc >= 0x802A4D84 && v_pc <= 0x802A4E14 { f_802a4d84(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A4E24 && v_pc <= 0x802A4EA8 { f_802a4e24(n); }
                        else                         if v_pc >= 0x802A4EBC && v_pc <= 0x802A4F2C { f_802a4ebc(n); }
                        else                         if v_pc >= 0x802A4F34 && v_pc <= 0x802A4F9C { f_802a4f34(n); }
                        else                         if v_pc >= 0x802A4FA4 && v_pc <= 0x802A5038 { f_802a4fa4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802A5858 {
                if v_pc < 0x802A5410 {
                    if v_pc < 0x802A5218 {
                        if v_pc >= 0x802A5040 && v_pc <= 0x802A50CC { f_802a5040(n); }
                        else                         if v_pc >= 0x802A50DC && v_pc <= 0x802A5178 { f_802a50dc(n); }
                        else                         if v_pc >= 0x802A5180 && v_pc <= 0x802A51FC { f_802a5180(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A5218 && v_pc <= 0x802A529C { f_802a5218(n); }
                        else                         if v_pc >= 0x802A52A0 && v_pc <= 0x802A5320 { f_802a52a0(n); }
                        else                         if v_pc >= 0x802A5334 && v_pc <= 0x802A539C { f_802a5334(n); }
                        else                         if v_pc >= 0x802A53A8 && v_pc <= 0x802A5408 { f_802a53a8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A55F4 {
                        if v_pc >= 0x802A5410 && v_pc <= 0x802A549C { f_802a5410(n); }
                        else                         if v_pc >= 0x802A54B0 && v_pc <= 0x802A554C { f_802a54b0(n); }
                        else                         if v_pc >= 0x802A5554 && v_pc <= 0x802A55CC { f_802a5554(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A55F4 && v_pc <= 0x802A5688 { f_802a55f4(n); }
                        else                         if v_pc >= 0x802A5698 && v_pc <= 0x802A56D0 { f_802a5698(n); }
                        else                         if v_pc >= 0x802A5720 && v_pc <= 0x802A57AC { f_802a5720(n); }
                        else                         if v_pc >= 0x802A57C4 && v_pc <= 0x802A5840 { f_802a57c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802A5C20 {
                    if v_pc < 0x802A59D4 {
                        if v_pc >= 0x802A5858 && v_pc <= 0x802A58C0 { f_802a5858(n); }
                        else                         if v_pc >= 0x802A58CC && v_pc <= 0x802A5920 { f_802a58cc(n); }
                        else                         if v_pc >= 0x802A5928 && v_pc <= 0x802A5990 { f_802a5928(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A59D4 && v_pc <= 0x802A5A54 { f_802a59d4(n); }
                        else                         if v_pc >= 0x802A5A64 && v_pc <= 0x802A5B00 { f_802a5a64(n); }
                        else                         if v_pc >= 0x802A5B08 && v_pc <= 0x802A5B6C { f_802a5b08(n); }
                        else                         if v_pc >= 0x802A5B90 && v_pc <= 0x802A5C18 { f_802a5b90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A5DD4 {
                        if v_pc >= 0x802A5C20 && v_pc <= 0x802A5C84 { f_802a5c20(n); }
                        else                         if v_pc >= 0x802A5C94 && v_pc <= 0x802A5D10 { f_802a5c94(n); }
                        else                         if v_pc >= 0x802A5D34 && v_pc <= 0x802A5DCC { f_802a5d34(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A5DD4 && v_pc <= 0x802A5E48 { f_802a5dd4(n); }
                        else                         if v_pc >= 0x802A5E60 && v_pc <= 0x802A5EF4 { f_802a5e60(n); }
                        else                         if v_pc >= 0x802A5EFC && v_pc <= 0x802A5F78 { f_802a5efc(n); }
                        else                         if v_pc >= 0x802A5F90 && v_pc <= 0x802A5FEC { f_802a5f90(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802A405C || nxt > 0x802A5FEC { return; }
    }
}

pub fn f_802a405c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A405C => {
                cyc += 8;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[16] as u32);
                n.w32((n.r[14] as u32).wrapping_add(0x8), n.r[17] as u32);
                n.w32((n.r[14] as u32).wrapping_add(0xC), n.r[18] as u32);
                n.w32((n.r[14] as u32).wrapping_add(0x10), n.r[19] as u32);
                n.w32((n.r[14] as u32).wrapping_add(0x14), n.r[20] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3FDC; return;
                } else {
                    cur_pc = 0x802A407C;
                }
            }
            0x802A407C => {
                cyc += 5;
                n.r[15] = n.lwl(n.r[15], n.r[9] as u32);
                n.r[15] = n.lwr(n.r[15], (n.r[9] as u32).wrapping_add(0x3));
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[14] as u32, n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802A40B4;
                } else {
                    cur_pc = 0x802A4090;
                }
            }
            0x802A4090 => {
                cyc += 9;
                n.r[1] = n.r8(n.r[9] as u32) as i8 as i64 as u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = n.r[15] | n.r[1];
                n.w16(n.r[14] as u32, n.r[15] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A4090; return; }
                    cur_pc = 0x802A4090;
                } else {
                    cur_pc = 0x802A40B4;
                }
            }
            0x802A40B4 => {
                cyc += 7;
                n.r[14] = n.r8(n.r[9] as u32) as u64;
                n.r[12] = n.r[30];
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = 0x0u64;
                n.r[16] = ((n.r[11] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0xC7), n.r[14] as u8);
                cur_pc = 0x802A40CC;
            }
            0x802A40CC => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4100; return;
                } else {
                    cur_pc = 0x802A40D4;
                }
            }
            0x802A40D4 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[9] as u32).wrapping_add(0x14)) as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A40E4u64;
                n.w8((n.r[16] as u32).wrapping_sub(0x1), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A4168; return;
            }
            0x802A40E4 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802A40F4;
                } else {
                    cur_pc = 0x802A40EC;
                }
            }
            0x802A40EC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A40F4u64;
                n.r[13] = n.r[9];
                n.cycles = cyc; n.pc = 0x802A41B0; return;
            }
            0x802A40F4 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x15)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A40CC; return; }
                    cur_pc = 0x802A40CC;
                } else {
                    n.cycles = cyc; n.pc = 0x802A4100; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4100(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4100 => {
                cyc += 6;
                n.r[14] = n.r8(n.r[9] as u32) as u64;
                n.r[30] = n.r[12];
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[16] = ((n.r[11] as u32).wrapping_add(0xD1)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0xD0), n.r[14] as u8);
                cur_pc = 0x802A4114;
            }
            0x802A4114 => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802A4134;
                } else {
                    cur_pc = 0x802A411C;
                }
            }
            0x802A411C => {
                cyc += 6;
                n.r[15] = n.r8(n.r[9] as u32) as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.w8((n.r[16] as u32).wrapping_sub(0x1), n.r[15] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A4114; return; }
                    cur_pc = 0x802A4114;
                } else {
                    cur_pc = 0x802A4134;
                }
            }
            0x802A4134 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3FB0; return;
                } else {
                    cur_pc = 0x802A413C;
                }
            }
            0x802A413C => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD304)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[11] as u32);
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD300)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[30] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A4168 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[13] = 0x0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF9890)) as i32 as i64 as u64;
                cur_pc = 0x802A4184;
            }
            0x802A4184 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[30];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A419C; return;
                } else {
                    cur_pc = 0x802A418C;
                }
            }
            0x802A418C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x50)) as u64;
                let b_taken = n.r[9] != n.r[2];
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A4184; return; }
                    cur_pc = 0x802A4184;
                } else {
                    cur_pc = 0x802A4198;
                }
            }
            0x802A4198 => {
                cyc += 2;
                n.r[13] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A419C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a419c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A419C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A41B0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[16]);
                n.w8((n.r[12] as u32).wrapping_add(0x59), 0u64 as u8);
                n.w8((n.r[12] as u32).wrapping_add(0x55), n.r[28] as u8);
                n.w8((n.r[12] as u32).wrapping_add(0x56), n.r[15] as u8);
                n.w16((n.r[12] as u32).wrapping_add(0x52), n.r[10] as u16);
                n.w8((n.r[12] as u32).wrapping_add(0x4F), n.r[25] as u8);
                n.w8((n.r[12] as u32).wrapping_add(0x50), n.r[2] as u8);
                n.w8((n.r[12] as u32).wrapping_add(0x57), n.r[14] as u8);
                n.w8((n.r[12] as u32).wrapping_add(0x58), n.r[17] as u8);
                n.r[1] = n.r8(n.r[13] as u32) as i8 as i64 as u64;
                n.r[3] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[4] = n.r8((n.r[13] as u32).wrapping_add(0x3)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[3] = n.r[3] | n.r[1];
                n.r[1] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as i8 as i64 as u64;
                n.r[5] = n.r8((n.r[13] as u32).wrapping_add(0x5)) as u64;
                n.r[6] = n.r8((n.r[13] as u32).wrapping_add(0x7)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = n.r[4] | n.r[1];
                n.r[1] = n.r8((n.r[13] as u32).wrapping_add(0x4)) as i8 as i64 as u64;
                n.r[7] = n.r8((n.r[13] as u32).wrapping_add(0x9)) as u64;
                n.r[8] = n.r8((n.r[13] as u32).wrapping_add(0xB)) as u64;
                n.cycles = cyc; n.pc = 0x802A4230; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4230(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4230 => {
                cyc += 33;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[5] = n.r[5] | n.r[1];
                n.r[1] = n.r8((n.r[13] as u32).wrapping_add(0x6)) as i8 as i64 as u64;
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0xD)) as u64;
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0xF)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[6] = n.r[6] | n.r[1];
                n.r[1] = n.r8((n.r[13] as u32).wrapping_add(0x8)) as i8 as i64 as u64;
                n.r[11] = n.r8((n.r[13] as u32).wrapping_add(0x11)) as u64;
                n.r[4] = ((n.r[4] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[7] = n.r[7] | n.r[1];
                n.r[1] = n.r8((n.r[13] as u32).wrapping_add(0xA)) as i8 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 3) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = n.r[8] | n.r[1];
                n.r[1] = n.r8((n.r[13] as u32).wrapping_add(0xC)) as i8 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = n.r[9] | n.r[1];
                n.r[1] = n.r8((n.r[13] as u32).wrapping_add(0xE)) as i8 as i64 as u64;
                n.r[16] = ((n.r[5] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = n.r[10] | n.r[1];
                n.r[1] = n.r8((n.r[13] as u32).wrapping_add(0x10)) as i8 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[18] = ((n.r[4] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = n.r[11] | n.r[1];
                n.cycles = cyc; n.pc = 0x802A42B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a42b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A42B0 => {
                cyc += 33;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[19] = ((n.r[5] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.dmult(n.r[15] as i64, n.r[19] as i64);
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[17] = ((n.r[3] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[3] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x28), n.r[3] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x2C), n.r[4] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x30), n.r[5] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x34), n.r[6] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x38), n.r[7] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x3C), n.r[8] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x40), n.r[9] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.w32((n.r[12] as u32).wrapping_add(0x48), n.r[11] as u32);
                n.r[20] = n.lo;
                n.dmult(n.r[16] as i64, n.r[18] as i64);
                n.r[21] = n.lo;
                n.r[20] = n.r[20].wrapping_sub(n.r[21]);
                n.fpu_dmtc1(0, n.r[20]);
                n.dmult(n.r[16] as i64, n.r[17] as i64);
                n.w64(n.r[12] as u32, n.r[20]);
                n.fpu_l(32, 0, 0);
                n.fpu_s(2, 0, 0, 0);
                n.r[21] = n.lo;
                n.dmult(n.r[14] as i64, n.r[19] as i64);
                n.r[22] = n.lo;
                n.cycles = cyc; n.pc = 0x802A4330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4330(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4330 => {
                cyc += 33;
                n.r[21] = n.r[21].wrapping_sub(n.r[22]);
                n.fpu_dmtc1(2, n.r[21]);
                n.dmult(n.r[14] as i64, n.r[18] as i64);
                n.w64((n.r[12] as u32).wrapping_add(0x8), n.r[21]);
                n.fpu_l(32, 2, 2);
                n.fpu_s(2, 2, 2, 2);
                n.fpu_s(0, 0, 0, 2);
                n.r[22] = n.lo;
                n.dmult(n.r[15] as i64, n.r[17] as i64);
                n.r[23] = n.lo;
                n.r[22] = n.r[22].wrapping_sub(n.r[23]);
                n.fpu_dmtc1(2, n.r[22]);
                n.dmult(n.r[20] as i64, n.r[6] as i64);
                n.w64((n.r[12] as u32).wrapping_add(0x10), n.r[22]);
                n.fpu_l(32, 2, 2);
                n.fpu_s(2, 2, 2, 2);
                n.fpu_s(0, 0, 0, 2);
                n.r[23] = n.lo;
                n.fpu_swc1(0, (n.r[12] as u32).wrapping_add(0x24));
                n.fpu_s(4, 0, 0, 0);
                n.dmult(n.r[21] as i64, n.r[7] as i64);
                n.r[24] = n.lo;
                n.r[23] = n.r[23].wrapping_add(n.r[24]);
                n.dmult(n.r[22] as i64, n.r[8] as i64);
                n.r[24] = n.lo;
                n.r[23] = n.r[23].wrapping_add(n.r[24]);
                n.r[23] = 0u64.wrapping_sub(n.r[23]);
                n.w64((n.r[12] as u32).wrapping_add(0x18), n.r[23]);
                n.fpu_swc1(0, (n.r[12] as u32).wrapping_add(0x20));
                cur_pc = 0x802A43B0;
            }
            0x802A43B0 => {
                cyc += 2;
                let b_taken = (n.r[20] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A43BC;
                } else {
                    cur_pc = 0x802A43B8;
                }
            }
            0x802A43B8 => {
                cyc += 2;
                n.r[20] = 0u64.wrapping_sub(n.r[20]);
                cur_pc = 0x802A43BC;
            }
            0x802A43BC => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A43C8; return;
                } else {
                    cur_pc = 0x802A43C4;
                }
            }
            0x802A43C4 => {
                cyc += 2;
                n.r[21] = 0u64.wrapping_sub(n.r[21]);
                n.cycles = cyc; n.pc = 0x802A43C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a43c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A43C8 => {
                cyc += 2;
                let b_taken = (n.r[22] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A43D4;
                } else {
                    cur_pc = 0x802A43D0;
                }
            }
            0x802A43D0 => {
                cyc += 2;
                n.r[22] = 0u64.wrapping_sub(n.r[22]);
                cur_pc = 0x802A43D4;
            }
            0x802A43D4 => {
                cyc += 3;
                n.r[1] = if (n.r[22] as i64) < (n.r[20] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[22] as i64) < (n.r[21] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A43F0;
                } else {
                    cur_pc = 0x802A43E0;
                }
            }
            0x802A43E0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A43F0;
                } else {
                    cur_pc = 0x802A43E8;
                }
            }
            0x802A43E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_add(0x4E), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x802A4418;
                } else {
                    cur_pc = 0x802A43F0;
                }
            }
            0x802A43F0 => {
                cyc += 3;
                n.r[1] = if (n.r[21] as i64) < (n.r[20] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[21] as i64) < (n.r[22] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A4410;
                } else {
                    cur_pc = 0x802A43FC;
                }
            }
            0x802A43FC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A4410;
                } else {
                    cur_pc = 0x802A4404;
                }
            }
            0x802A4404 => {
                cyc += 3;
                n.r[21] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_add(0x4E), n.r[21] as u8);
                if b_taken {
                    cur_pc = 0x802A4418;
                } else {
                    cur_pc = 0x802A4410;
                }
            }
            0x802A4410 => {
                cyc += 3;
                n.r[21] = 0x2u64;
                n.w8((n.r[12] as u32).wrapping_add(0x4E), n.r[21] as u8);
                cur_pc = 0x802A4418;
            }
            0x802A4418 => {
                cyc += 19;
                n.r[1] = n.r8((n.r[13] as u32).wrapping_add(0x12)) as u64;
                n.r[20] = n.r8((n.r[13] as u32).wrapping_add(0x13)) as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x54), 0u64 as u8);
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[20] = n.r[20] | n.r[1];
                n.w16((n.r[12] as u32).wrapping_add(0x4C), n.r[20] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4464(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4464 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[8] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.mult(n.r[9] as i32, n.r[10] as i32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDB10)) as i32 as i64 as u64;
                n.r[14] = n.r[13];
                n.r[9] = n.lo;
                cur_pc = 0x802A449C;
            }
            0x802A449C => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802A44C8;
                } else {
                    cur_pc = 0x802A44A4;
                }
            }
            0x802A44A4 => {
                cyc += 9;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[1] = (n.r[14] as u32) as i32 as i64 as u64;
                n.r[14] = n.lwl(n.r[14], (n.r[1] as u32).wrapping_sub(0x4));
                n.r[14] = n.lwr(n.r[14], (n.r[1] as u32).wrapping_sub(0x1));
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A449C; return; }
                    cur_pc = 0x802A449C;
                } else {
                    cur_pc = 0x802A44C8;
                }
            }
            0x802A44C8 => {
                cyc += 7;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A44E4 => {
                cyc += 3;
                n.r[2] = n.r[5] & 0x3u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802A44FC;
                } else {
                    cur_pc = 0x802A44F0;
                }
            }
            0x802A44F0 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFFFFFFFFF8u64;
                n.r[5] = n.r[5] & n.r[2];
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802A44FC;
            }
            0x802A44FC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[5];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4510(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4510 => {
                cyc += 30;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3248)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, 0u64 as u16);
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2B90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x2B88)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE714)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE716)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[8] as u32) as u64;
                n.r[9] = n.r16(n.r[9] as u32) as u64;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x3178)) as i32 as i64 as u64;
                n.r[10] = 0x0u64;
                n.r[8] = n.lo;
                cur_pc = 0x802A4584;
            }
            0x802A4584 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A45A4; return;
                } else {
                    cur_pc = 0x802A458C;
                }
            }
            0x802A458C => {
                cyc += 6;
                n.w16(n.r[9] as u32, n.r[10] as u16);
                n.w16(n.r[11] as u32, n.r[10] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A4584; return; }
                    cur_pc = 0x802A4584;
                } else {
                    n.cycles = cyc; n.pc = 0x802A45A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a45a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A45A4 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3170)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.w16(n.r[11] as u32, n.r[10] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A45D4 => {
                cyc += 26;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3248)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[4] as u16);
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2B90)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x2B88)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE714)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE716)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[8] as u32) as u64;
                n.r[9] = n.r16(n.r[9] as u32) as u64;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x3178)) as i32 as i64 as u64;
                n.r[10] = 0x0u64;
                n.r[8] = n.lo;
                cur_pc = 0x802A4638;
            }
            0x802A4638 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4658; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A4640; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4640(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4640 => {
                cyc += 6;
                n.w16(n.r[9] as u32, n.r[10] as u16);
                n.w16(n.r[11] as u32, n.r[10] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4638; return;
                } else {
                    cur_pc = 0x802A4658;
                }
            }
            0x802A4658 => {
                cyc += 9;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3170)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.w16(n.r[11] as u32, n.r[10] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A467C => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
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
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3248)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[8] as u32) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802A46D0;
                } else {
                    cur_pc = 0x802A46C0;
                }
            }
            0x802A46C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A46C8u64;
                n.cycles = cyc; n.pc = 0x802A470C; return;
            }
            0x802A46C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A46D8; return;
                } else {
                    cur_pc = 0x802A46D0;
                }
            }
            0x802A46D0 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x802A46D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a46d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A46D8 => {
                cyc += 13;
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
            0x802A470C => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2B88)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x2B90)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A47EC; return;
                } else {
                    cur_pc = 0x802A4730;
                }
            }
            0x802A4730 => {
                cyc += 15;
                n.r[18] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[19] = n.r16((n.r[4] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.w16(n.r[11] as u32, 0u64 as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x2), 0u64 as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x3170)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803C0000u64;
                n.r[14] = 0xFFFFFFFF803C0000u64;
                n.w16((n.r[11] as u32).wrapping_add(0x4), n.r[18] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x6), n.r[19] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x3178)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                cur_pc = 0x802A4768;
            }
            0x802A4768 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A47D0; return;
                } else {
                    cur_pc = 0x802A4770;
                }
            }
            0x802A4770 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[15] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A477C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a477c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A477C => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[14];
                if b_taken {
                    cur_pc = 0x802A47C0;
                } else {
                    cur_pc = 0x802A4784;
                }
            }
            0x802A4784 => {
                cyc += 4;
                n.r[9] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A479C;
                } else {
                    cur_pc = 0x802A4794;
                }
            }
            0x802A4794 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A477C; return; }
                    cur_pc = 0x802A477C;
                } else {
                    cur_pc = 0x802A479C;
                }
            }
            0x802A479C => {
                cyc += 2;
                n.w16(n.r[8] as u32, n.r[15] as u16);
                cur_pc = 0x802A47A0;
            }
            0x802A47A0 => {
                cyc += 5;
                n.r[15] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x2), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[14];
                if b_taken {
                    n.r[9] = n.r[15];
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A47A0; return; }
                    cur_pc = 0x802A47A0;
                } else {
                    cur_pc = 0x802A47B4;
                }
            }
            0x802A47B4 => {
                cyc += 3;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4768; return;
                } else {
                    cur_pc = 0x802A47C0;
                }
            }
            0x802A47C0 => {
                cyc += 4;
                n.w16(n.r[14] as u32, n.r[15] as u16);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4768; return;
                } else {
                    cur_pc = 0x802A47D0;
                }
            }
            0x802A47D0 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.w16(n.r[14] as u32, n.r[15] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3178)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x3170)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802A47EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a47ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A47EC => {
                cyc += 14;
                n.r[22] = n.r32((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[21] = 0xFFFFFFFF803C0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x3170)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[16] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[17] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[18] = n.r16((n.r[11] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[19] = n.r16((n.r[11] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[20] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[23] = n.r16((n.r[4] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[24] = n.r16((n.r[4] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4824u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A484C; return;
            }
            0x802A4824 => {
                cyc += 10;
                n.r[20] = 0xFFFFFFFF803C0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x3170)) as i32 as i64 as u64;
                n.w32(n.r[20] as u32, n.r[21] as u32);
                n.r[20] = 0xFFFFFFFF803C0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x2B88)) as i32 as i64 as u64;
                n.w32(n.r[20] as u32, n.r[11] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A484C => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[18]);
                n.r[31] = 0xFFFFFFFF802A4878u64;
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[19]);
                n.cycles = cyc; n.pc = 0x802A49A8; return;
            }
            0x802A4878 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A4880u64;
                n.cycles = cyc; n.pc = 0x802A4A50; return;
            }
            0x802A4880 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A4888u64;
                n.cycles = cyc; n.pc = 0x802A4B0C; return;
            }
            0x802A4888 => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A497C; return;
                } else {
                    cur_pc = 0x802A4890;
                }
            }
            0x802A4890 => {
                cyc += 3;
                n.r[2] = 0x1u64;
                let b_taken = n.r[18] != n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A48BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A489C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a489c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A489C => {
                cyc += 2;
                let b_taken = n.r[19] != n.r[2];
                if b_taken {
                    cur_pc = 0x802A48BC;
                } else {
                    cur_pc = 0x802A48A4;
                }
            }
            0x802A48A4 => {
                cyc += 6;
                n.mult(n.r[17] as i32, n.r[20] as i32);
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[3] = n.lo;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[21] as u32).wrapping_sub(0x2), n.r[3] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A497C; return;
                } else {
                    cur_pc = 0x802A48BC;
                }
            }
            0x802A48BC => {
                cyc += 7;
                n.r[9] = n.r[18];
                n.r[10] = n.r[19];
                n.r[18] = ((n.r[18] as u32) >> 1) as i32 as i64 as u64;
                n.r[4] = n.r[16];
                n.r[8] = n.r[17];
                let b_taken = n.r[18] == 0u64;
                n.r[19] = ((n.r[19] as u32) >> 1) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A48F4;
                } else {
                    cur_pc = 0x802A48D8;
                }
            }
            0x802A48D8 => {
                cyc += 2;
                let b_taken = n.r[19] == 0u64;
                if b_taken {
                    cur_pc = 0x802A48F4;
                } else {
                    cur_pc = 0x802A48E0;
                }
            }
            0x802A48E0 => {
                cyc += 6;
                n.w16(n.r[11] as u32, n.r[16] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x2), n.r[17] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x4), n.r[18] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x6), n.r[19] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802A48F4;
            }
            0x802A48F4 => {
                cyc += 4;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[9] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    cur_pc = 0x802A4920;
                } else {
                    cur_pc = 0x802A4904;
                }
            }
            0x802A4904 => {
                cyc += 2;
                let b_taken = n.r[19] == 0u64;
                if b_taken {
                    cur_pc = 0x802A4920;
                } else {
                    cur_pc = 0x802A490C;
                }
            }
            0x802A490C => {
                cyc += 6;
                n.w16(n.r[11] as u32, n.r[16] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x2), n.r[17] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x4), n.r[18] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x6), n.r[19] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802A4920;
            }
            0x802A4920 => {
                cyc += 5;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[9] as u32) >> 1) as i32 as i64 as u64;
                n.r[16] = n.r[4];
                let b_taken = n.r[18] == 0u64;
                n.r[19] = ((n.r[10] as u32).wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4950; return;
                } else {
                    cur_pc = 0x802A4934;
                }
            }
            0x802A4934 => {
                cyc += 2;
                let b_taken = n.r[19] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4950; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A493C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a493c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A493C => {
                cyc += 6;
                n.w16(n.r[11] as u32, n.r[16] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x2), n.r[17] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x4), n.r[18] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x6), n.r[19] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802A4950;
            }
            0x802A4950 => {
                cyc += 4;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[9] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    cur_pc = 0x802A497C;
                } else {
                    cur_pc = 0x802A4960;
                }
            }
            0x802A4960 => {
                cyc += 2;
                let b_taken = n.r[19] == 0u64;
                if b_taken {
                    cur_pc = 0x802A497C;
                } else {
                    cur_pc = 0x802A4968;
                }
            }
            0x802A4968 => {
                cyc += 6;
                n.w16(n.r[11] as u32, n.r[16] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x2), n.r[17] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x4), n.r[18] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x6), n.r[19] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802A497C;
            }
            0x802A497C => {
                cyc += 11;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A49A8 => {
                cyc += 2;
                n.mult(n.r[17] as i32, n.r[20] as i32);
                n.cycles = cyc; n.pc = 0x802A49AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a49ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A49AC => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.r[20] = ((n.r[20] as u32) << 2) as i32 as i64 as u64;
                n.r[3] = 0x7FFFu64;
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32) << 2) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[22] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFFFFFF8000u64;
                n.r[5] = n.r[2];
                cur_pc = 0x802A49E8;
            }
            0x802A49E8 => {
                cyc += 2;
                n.r[6] = n.r[18];
                cur_pc = 0x802A49EC;
            }
            0x802A49EC => {
                cyc += 5;
                n.r[7] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[2] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = if (n.r[7] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A4A04;
                } else {
                    cur_pc = 0x802A4A00;
                }
            }
            0x802A4A00 => {
                cyc += 2;
                n.r[3] = n.r[7];
                cur_pc = 0x802A4A04;
            }
            0x802A4A04 => {
                cyc += 3;
                n.r[1] = if (n.r[4] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802A4A14;
                } else {
                    cur_pc = 0x802A4A10;
                }
            }
            0x802A4A10 => {
                cyc += 2;
                n.r[4] = n.r[8];
                cur_pc = 0x802A4A14;
            }
            0x802A4A14 => {
                cyc += 3;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[6] != 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A49EC; return; }
                    cur_pc = 0x802A49EC;
                } else {
                    cur_pc = 0x802A4A20;
                }
            }
            0x802A4A20 => {
                cyc += 4;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[19] != 0u64;
                n.r[2] = n.r[5];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A49E8; return; }
                    cur_pc = 0x802A49E8;
                } else {
                    n.cycles = cyc; n.pc = 0x802A4A30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4a30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4A30 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A4A50 => {
                cyc += 2;
                n.multu(n.r[16] as u32, n.r[23] as u32);
                cur_pc = 0x802A4A54;
            }
            0x802A4A54 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[10]);
                n.r[14] = ((n.r[16] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[6] as u32).wrapping_add(0x2), n.r[3] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x12), n.r[3] as u16);
                n.r[9] = n.lo;
                n.w16(n.r[6] as u32, n.r[9] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x22), n.r[3] as u16);
                n.multu(n.r[17] as u32, n.r[24] as u32);
                n.w16((n.r[6] as u32).wrapping_add(0x30), n.r[9] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x32), n.r[3] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x40), n.r[9] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x42), n.r[4] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x52), n.r[4] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x62), n.r[4] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x70), n.r[9] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x72), n.r[4] as u16);
                n.r[10] = n.lo;
                n.w16((n.r[6] as u32).wrapping_add(0x4), n.r[10] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x14), n.r[10] as u16);
                n.multu(n.r[14] as u32, n.r[23] as u32);
                n.r[14] = ((n.r[17] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.w16((n.r[6] as u32).wrapping_add(0x44), n.r[10] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x54), n.r[10] as u16);
                n.r[11] = n.lo;
                n.w16((n.r[6] as u32).wrapping_add(0x10), n.r[11] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x20), n.r[11] as u16);
                n.cycles = cyc; n.pc = 0x802A4AD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4ad0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4AD0 => {
                cyc += 2;
                n.multu(n.r[14] as u32, n.r[24] as u32);
                cur_pc = 0x802A4AD4;
            }
            0x802A4AD4 => {
                cyc += 14;
                n.w16((n.r[6] as u32).wrapping_add(0x50), n.r[11] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x60), n.r[11] as u16);
                n.r[12] = n.lo;
                n.w16((n.r[6] as u32).wrapping_add(0x24), n.r[12] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x34), n.r[12] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x64), n.r[12] as u16);
                n.w16((n.r[6] as u32).wrapping_add(0x74), n.r[12] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A4B0C => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x18EC)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[24]);
                let b_taken = n.r[8] != n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4B5C; return;
                } else {
                    cur_pc = 0x802A4B48;
                }
            }
            0x802A4B48 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x18EA)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4CA0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A4B5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4b5c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4B5C => {
                cyc += 33;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE740)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.w32((n.r[8] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[9] = 0x0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF802E0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x6820)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802E0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x68F0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802E0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x77B0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[9] = 0x1000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEE60)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.r[9] = 0x800u64;
                n.w32((n.r[8] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE780)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[9] = 0x400u64;
                n.w32((n.r[8] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFEB80)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x2B80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A4BDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4bdc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4BDC => {
                cyc += 26;
                n.w32((n.r[8] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFAFB0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x48), n.r[9] as u32);
                n.r[9] = 0x900u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.r[9] = 0x1u64;
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x53D8)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x54), n.r[9] as u32);
                n.r[9] = 0x4D3u64;
                n.w32((n.r[8] as u32).wrapping_add(0x58), n.r[9] as u32);
                n.r[9] = 0x0u64;
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x40), n.r[5] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x56D8)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x44), n.r[7] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x50), n.r[9] as u32);
                n.r[20] = n.r[8];
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = n.r[6];
                n.r[31] = 0xFFFFFFFF802A4C44u64;
                n.r[5] = 0x80u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x802A4C44 => {
                cyc += 3;
                n.r[4] = n.r[20];
                n.r[31] = 0xFFFFFFFF802A4C50u64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x802A4C50 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEB80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4C60u64;
                n.r[5] = 0x20u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            0x802A4C60 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x5440)) as i32 as i64 as u64;
                n.r[4] = ((n.r[6] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF803C0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE740)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4C7Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802A4C7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A4C84u64;
                n.r[4] = 0x4D3u64;
                n.cycles = cyc; n.pc = 0x80285110; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4c84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4C84 => {
                cyc += 7;
                n.r[5] = 0xFFFFFFFF803C0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEB80)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE8000000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[6] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A4CA8;
                } else {
                    cur_pc = 0x802A4CA0;
                }
            }
            0x802A4CA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[14] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802A4CAC;
                } else {
                    cur_pc = 0x802A4CA8;
                }
            }
            0x802A4CA8 => {
                cyc += 2;
                n.r[14] = 0x0u64;
                cur_pc = 0x802A4CAC;
            }
            0x802A4CAC => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4cdc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4CDC => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.r[10] = n.r[5];
                n.r[5] = n.r[4];
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[28]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8074)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = n.r[6];
                n.r[9] = n.r[7];
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4D34u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A4E4C; return;
            }
            0x802A4D34 => {
                cyc += 10;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[5] = n.r[10];
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4D5Cu64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A4E4C; return;
            }
            0x802A4D5C => {
                cyc += 10;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4D84u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A4E4C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4d84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4D84 => {
                cyc += 10;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4DACu64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A4E4C; return;
            }
            0x802A4DAC => {
                cyc += 6;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4DC4u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A4DE8; return;
            }
            0x802A4DC4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A4DCCu64;
                n.cycles = cyc; n.pc = 0x802A5020; return;
            }
            0x802A4DCC => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A4DE8 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[10] = 0xFFFFFFFF80000000u64;
                n.r[9] = 0xFFFFFFFFB8000000u64;
                cur_pc = 0x802A4DF8;
            }
            0x802A4DF8 => {
                cyc += 2;
                let b_taken = n.r[6] == n.r[7];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4E2C; return;
                } else {
                    cur_pc = 0x802A4E00;
                }
            }
            0x802A4E00 => {
                cyc += 6;
                n.r[11] = ((n.r[6] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x6000000u64;
                n.w32(n.r[5] as u32, n.r[1] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802A4E14;
            }
            0x802A4E14 => {
                cyc += 4;
                n.r[8] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[9];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A4E14; return; }
                    cur_pc = 0x802A4E14;
                } else {
                    n.cycles = cyc; n.pc = 0x802A4E24; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4e24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4E24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4DF8; return;
                } else {
                    cur_pc = 0x802A4E2C;
                }
            }
            0x802A4E2C => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32(n.r[5] as u32, n.r[1] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A4E4C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.r[8] = n.r32((n.r[4] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A4E70;
            }
            0x802A4E70 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    cur_pc = 0x802A4E8C;
                } else {
                    cur_pc = 0x802A4E78;
                }
            }
            0x802A4E78 => {
                cyc += 5;
                n.r[10] = n.r64(n.r[8] as u32);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[5] as u32).wrapping_sub(0x8), n.r[10]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A4E70; return; }
                    cur_pc = 0x802A4E70;
                } else {
                    cur_pc = 0x802A4E8C;
                }
            }
            0x802A4E8C => {
                cyc += 3;
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x2EB0)) as i32 as i64 as u64;
                cur_pc = 0x802A4E94;
            }
            0x802A4E94 => {
                cyc += 2;
                let b_taken = n.r[6] == n.r[7];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4FF0; return;
                } else {
                    cur_pc = 0x802A4E9C;
                }
            }
            0x802A4E9C => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[12] = n.r32((n.r[6] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                cur_pc = 0x802A4EA8;
            }
            0x802A4EA8 => {
                cyc += 5;
                n.r[9] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = if (n.r[9] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4FE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A4EBC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4ebc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4EBC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4EA8; return;
                } else {
                    cur_pc = 0x802A4EC4;
                }
            }
            0x802A4EC4 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4FE8; return;
                } else {
                    cur_pc = 0x802A4ECC;
                }
            }
            0x802A4ECC => {
                cyc += 4;
                n.r[12] = n.r32((n.r[6] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4EDCu64;
                n.w16((n.r[3] as u32).wrapping_sub(0x2), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x802A50DC; return;
            }
            0x802A4EDC => {
                cyc += 3;
                n.r[13] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4EE8u64;
                n.r[14] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A51FC; return;
            }
            0x802A4EE8 => {
                cyc += 3;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = n.r[6] == n.r[7];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4F4C; return;
                } else {
                    cur_pc = 0x802A4EF4;
                }
            }
            0x802A4EF4 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[6] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4F4C; return;
                } else {
                    cur_pc = 0x802A4F00;
                }
            }
            0x802A4F00 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[15] = n.r32((n.r[6] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                cur_pc = 0x802A4F0C;
            }
            0x802A4F0C => {
                cyc += 5;
                n.r[10] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A4EE8; return; }
                    cur_pc = 0x802A4EE8;
                } else {
                    cur_pc = 0x802A4F20;
                }
            }
            0x802A4F20 => {
                cyc += 3;
                n.r[1] = if (n.r[10] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A4F0C; return; }
                    cur_pc = 0x802A4F0C;
                } else {
                    cur_pc = 0x802A4F2C;
                }
            }
            0x802A4F2C => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[15];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A4EE8; return; }
                    cur_pc = 0x802A4EE8;
                } else {
                    n.cycles = cyc; n.pc = 0x802A4F34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4f34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4F34 => {
                cyc += 4;
                n.r[28] = 0x0u64;
                n.r[13] = n.r32((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4F44u64;
                n.r[14] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A51FC; return;
            }
            0x802A4F44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4EE8; return;
                } else {
                    cur_pc = 0x802A4F4C;
                }
            }
            0x802A4F4C => {
                cyc += 2;
                n.r[15] = n.r[24];
                cur_pc = 0x802A4F50;
            }
            0x802A4F50 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4E94; return;
                } else {
                    cur_pc = 0x802A4F58;
                }
            }
            0x802A4F58 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4E94; return;
                } else {
                    cur_pc = 0x802A4F68;
                }
            }
            0x802A4F68 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4FD4; return;
                } else {
                    cur_pc = 0x802A4F70;
                }
            }
            0x802A4F70 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[9] = n.r32((n.r[15] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                cur_pc = 0x802A4F80;
            }
            0x802A4F80 => {
                cyc += 4;
                n.r[2] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4FD4; return;
                } else {
                    cur_pc = 0x802A4F90;
                }
            }
            0x802A4F90 => {
                cyc += 4;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[16] = n.r[10];
                n.r[17] = n.r[9];
                cur_pc = 0x802A4F9C;
            }
            0x802A4F9C => {
                cyc += 2;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A4F80; return; }
                    cur_pc = 0x802A4F80;
                } else {
                    n.cycles = cyc; n.pc = 0x802A4FA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a4fa4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A4FA4 => {
                cyc += 3;
                n.r[18] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                let b_taken = n.r[18] == n.r[2];
                n.r[1] = if (n.r[2] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A4FC4;
                } else {
                    cur_pc = 0x802A4FB0;
                }
            }
            0x802A4FB0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4F80; return;
                } else {
                    cur_pc = 0x802A4FB8;
                }
            }
            0x802A4FB8 => {
                cyc += 3;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4F9C; return;
                } else {
                    cur_pc = 0x802A4FC4;
                }
            }
            0x802A4FC4 => {
                cyc += 4;
                n.r[28] = 0x0u64;
                n.r[13] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A4FD4u64;
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A51FC; return;
            }
            0x802A4FD4 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[15] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4F50; return;
                } else {
                    cur_pc = 0x802A4FE8;
                }
            }
            0x802A4FE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4E94; return;
                } else {
                    cur_pc = 0x802A4FF0;
                }
            }
            0x802A4FF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A4FF8u64;
                n.cycles = cyc; n.pc = 0x802A5334; return;
            }
            0x802A4FF8 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32(n.r[5] as u32, n.r[1] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5020 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A5038;
            }
            0x802A5038 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A50CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5040; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5040(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5040 => {
                cyc += 5;
                n.r[6] = n.r16((n.r[2] as u32).wrapping_add(0xA)) as u64;
                n.r[5] = n.r16((n.r[2] as u32).wrapping_add(0x8)) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[5] != n.r[6];
                if b_taken {
                    cur_pc = 0x802A5074;
                } else {
                    cur_pc = 0x802A5054;
                }
            }
            0x802A5054 => {
                cyc += 5;
                n.r[6] = n.r8((n.r[2] as u32).wrapping_add(0x5)) as u64;
                n.r[5] = n.r8((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[5] != n.r[6];
                if b_taken {
                    cur_pc = 0x802A506C;
                } else {
                    cur_pc = 0x802A5068;
                }
            }
            0x802A5068 => {
                cyc += 2;
                n.r[6] = 0x0u64;
                cur_pc = 0x802A506C;
            }
            0x802A506C => {
                cyc += 3;
                n.w8((n.r[2] as u32).wrapping_add(0x5), n.r[6] as u8);
                n.r[6] = 0x0u64;
                cur_pc = 0x802A5074;
            }
            0x802A5074 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[2] as u32).wrapping_add(0x6)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802A50B4;
                } else {
                    cur_pc = 0x802A5080;
                }
            }
            0x802A5080 => {
                cyc += 12;
                n.r[5] = 0xFFu64;
                n.multu(n.r[5] as u32, n.r[6] as u32);
                n.r[7] = n.r16((n.r[2] as u32).wrapping_add(0x8)) as u64;
                n.r[5] = n.lo;
                n.divu(n.r[5] as u32, n.r[7] as u32);
                n.r[5] = n.lo;
                n.r[5] = n.lo;
                n.w8((n.r[2] as u32).wrapping_add(0x7), n.r[5] as u8);
                let b_taken = n.r[7] != 0u64;
                if b_taken {
                    cur_pc = 0x802A50B4;
                } else {
                    cur_pc = 0x802A50B0;
                }
            }
            0x802A50B0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A50B0); return;
            }
            0x802A50B4 => {
                cyc += 6;
                n.r[5] = n.r8((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.w16((n.r[2] as u32).wrapping_add(0xA), n.r[6] as u16);
                n.r[5] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5038; return;
                } else {
                    cur_pc = 0x802A50CC;
                }
            }
            0x802A50CC => {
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

pub fn f_802a50dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A50DC => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A5104;
            }
            0x802A5104 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A51DC; return;
                } else {
                    cur_pc = 0x802A510C;
                }
            }
            0x802A510C => {
                cyc += 3;
                n.r[5] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = n.r[5] == n.r[12];
                if b_taken {
                    cur_pc = 0x802A512C;
                } else {
                    cur_pc = 0x802A5118;
                }
            }
            0x802A5118 => {
                cyc += 5;
                n.r[6] = n.r8((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.r[6] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5104; return; }
                    cur_pc = 0x802A5104;
                } else {
                    cur_pc = 0x802A512C;
                }
            }
            0x802A512C => {
                cyc += 3;
                n.r[6] = n.r8((n.r[2] as u32).wrapping_add(0x5)) as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    cur_pc = 0x802A5158;
                } else {
                    cur_pc = 0x802A5138;
                }
            }
            0x802A5138 => {
                cyc += 8;
                n.r[5] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3240)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[3] as u32, n.r[5] as u32);
                if b_taken {
                    cur_pc = 0x802A5164;
                } else {
                    cur_pc = 0x802A5158;
                }
            }
            0x802A5158 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3240)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, 0u32);
                cur_pc = 0x802A5164;
            }
            0x802A5164 => {
                cyc += 5;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x6)) as u64;
                n.r[28] = 0xFFFFFFFF803C0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x324A)) as i32 as i64 as u64;
                let b_taken = n.r[3] != 0u64;
                n.w8(n.r[28] as u32, n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5188; return;
                } else {
                    cur_pc = 0x802A5178;
                }
            }
            0x802A5178 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A51DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5180; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5180(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5180 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[28] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802A51E0;
                } else {
                    cur_pc = 0x802A5188;
                }
            }
            0x802A5188 => {
                cyc += 4;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x4)) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[3] != n.r[6];
                if b_taken {
                    cur_pc = 0x802A51A8;
                } else {
                    cur_pc = 0x802A5198;
                }
            }
            0x802A5198 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3244)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[3] as u32, 0u32);
                if b_taken {
                    cur_pc = 0x802A51C4;
                } else {
                    cur_pc = 0x802A51A8;
                }
            }
            0x802A51A8 => {
                cyc += 8;
                n.r[5] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3244)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[5] as u32);
                cur_pc = 0x802A51C4;
            }
            0x802A51C4 => {
                cyc += 6;
                n.r[5] = n.r8((n.r[2] as u32).wrapping_add(0x7)) as u64;
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x324B)) as i32 as i64 as u64;
                n.r[28] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[3] as u32, n.r[5] as u8);
                if b_taken {
                    cur_pc = 0x802A51E0;
                } else {
                    cur_pc = 0x802A51DC;
                }
            }
            0x802A51DC => {
                cyc += 2;
                n.r[28] = 0x0u64;
                cur_pc = 0x802A51E0;
            }
            0x802A51E0 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A51FC => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[6]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[6] = n.r[5];
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A5218; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5218(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5218 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[14];
                if b_taken {
                    cur_pc = 0x802A5234;
                } else {
                    cur_pc = 0x802A5220;
                }
            }
            0x802A5220 => {
                cyc += 5;
                n.r[2] = n.r64(n.r[13] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[5] as u32).wrapping_sub(0x8), n.r[2]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5218; return; }
                    cur_pc = 0x802A5218;
                } else {
                    cur_pc = 0x802A5234;
                }
            }
            0x802A5234 => {
                cyc += 2;
                let b_taken = n.r[28] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5320; return;
                } else {
                    cur_pc = 0x802A523C;
                }
            }
            0x802A523C => {
                cyc += 4;
                n.r[28] = 0xFFFFFFFF803C0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x3240)) as i32 as i64 as u64;
                n.r[28] = n.r32(n.r[28] as u32) as i32 as i64 as u64;
                cur_pc = 0x802A5248;
            }
            0x802A5248 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[7]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[7] = 0xFFFFFFFFFF000000u64;
                cur_pc = 0x802A5258;
            }
            0x802A5258 => {
                cyc += 7;
                n.r[2] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFDu64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = n.r[2] & n.r[7];
                n.r[2] = ((n.r[2] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5258; return; }
                    cur_pc = 0x802A5258;
                } else {
                    cur_pc = 0x802A5274;
                }
            }
            0x802A5274 => {
                cyc += 2;
                let b_taken = n.r[28] == 0u64;
                if b_taken {
                    cur_pc = 0x802A5280;
                } else {
                    cur_pc = 0x802A527C;
                }
            }
            0x802A527C => {
                cyc += 2;
                n.w32((n.r[6] as u32).wrapping_sub(0x4), n.r[28] as u32);
                cur_pc = 0x802A5280;
            }
            0x802A5280 => {
                cyc += 7;
                n.r[28] = 0xFFFFFFFF803C0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x324A)) as i32 as i64 as u64;
                n.r[28] = n.r8(n.r[28] as u32) as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let b_taken = n.r[28] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5320; return;
                } else {
                    cur_pc = 0x802A529C;
                }
            }
            0x802A529C => {
                cyc += 2;
                n.r[28] = 0xFFFFFFFFFF000000u64;
                n.cycles = cyc; n.pc = 0x802A52A0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a52a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A52A0 => {
                cyc += 7;
                n.r[2] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFDu64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = n.r[2] & n.r[28];
                n.r[2] = ((n.r[2] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A52A0; return; }
                    cur_pc = 0x802A52A0;
                } else {
                    cur_pc = 0x802A52BC;
                }
            }
            0x802A52BC => {
                cyc += 5;
                n.r[28] = 0xFFFFFFFF803C0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x3244)) as i32 as i64 as u64;
                n.r[28] = n.r32(n.r[28] as u32) as i32 as i64 as u64;
                let b_taken = n.r[28] == 0u64;
                if b_taken {
                    cur_pc = 0x802A52D4;
                } else {
                    cur_pc = 0x802A52D0;
                }
            }
            0x802A52D0 => {
                cyc += 2;
                n.w32((n.r[6] as u32).wrapping_sub(0x4), n.r[28] as u32);
                cur_pc = 0x802A52D4;
            }
            0x802A52D4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[7]);
                n.r[28] = 0xFFFFFFFFFF000000u64;
                cur_pc = 0x802A52E4;
            }
            0x802A52E4 => {
                cyc += 7;
                n.r[2] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFAu64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = n.r[2] & n.r[28];
                n.r[7] = ((n.r[7] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[7] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A52E4; return; }
                    cur_pc = 0x802A52E4;
                } else {
                    cur_pc = 0x802A5300;
                }
            }
            0x802A5300 => {
                cyc += 9;
                n.r[28] = 0xFFFFFFFF803C0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x324B)) as i32 as i64 as u64;
                n.r[28] = n.r8(n.r[28] as u32) as u64;
                n.r[2] = n.r[2] | n.r[28];
                n.w32((n.r[6] as u32).wrapping_sub(0x8), n.r[2] as u32);
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802A5320;
            }
            0x802A5320 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5334(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5334 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFFFFFFFFFEu64;
                cur_pc = 0x802A5340;
            }
            0x802A5340 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A54F4; return;
                } else {
                    cur_pc = 0x802A5348;
                }
            }
            0x802A5348 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[9] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x30A8)) as i32 as i64 as u64;
                cur_pc = 0x802A5358;
            }
            0x802A5358 => {
                cyc += 4;
                n.r[11] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A54E4; return;
                } else {
                    cur_pc = 0x802A5368;
                }
            }
            0x802A5368 => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[13] = n.r[12];
                n.r[14] = n.r[9];
                cur_pc = 0x802A5374;
            }
            0x802A5374 => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5358; return; }
                    cur_pc = 0x802A5358;
                } else {
                    cur_pc = 0x802A537C;
                }
            }
            0x802A537C => {
                cyc += 3;
                n.r[15] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                let b_taken = n.r[15] == n.r[11];
                n.r[1] = if (n.r[11] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802A539C;
                } else {
                    cur_pc = 0x802A5388;
                }
            }
            0x802A5388 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5358; return; }
                    cur_pc = 0x802A5358;
                } else {
                    cur_pc = 0x802A5390;
                }
            }
            0x802A5390 => {
                cyc += 3;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5374; return; }
                    cur_pc = 0x802A5374;
                } else {
                    cur_pc = 0x802A539C;
                }
            }
            0x802A539C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x2EB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A53A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a53a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A53A8 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[3];
                if b_taken {
                    cur_pc = 0x802A53D0;
                } else {
                    cur_pc = 0x802A53B0;
                }
            }
            0x802A53B0 => {
                cyc += 4;
                n.r[12] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A53D0;
                } else {
                    cur_pc = 0x802A53C0;
                }
            }
            0x802A53C0 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[10];
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A54E4; return;
                } else {
                    cur_pc = 0x802A53C8;
                }
            }
            0x802A53C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A53A8; return; }
                    cur_pc = 0x802A53A8;
                } else {
                    cur_pc = 0x802A53D0;
                }
            }
            0x802A53D0 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[8];
                if b_taken {
                    cur_pc = 0x802A53E8;
                } else {
                    cur_pc = 0x802A53D8;
                }
            }
            0x802A53D8 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A53F4;
                } else {
                    cur_pc = 0x802A53E8;
                }
            }
            0x802A53E8 => {
                cyc += 4;
                n.r[11] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A53F4;
            }
            0x802A53F4 => {
                cyc += 3;
                n.r[8] = n.r[10];
                n.r[31] = 0xFFFFFFFF802A5400u64;
                n.r[12] = n.r[8];
                n.cycles = cyc; n.pc = 0x802A50DC; return;
            }
            0x802A5400 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A5408;
            }
            0x802A5408 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5424; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5410; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5410(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5410 => {
                cyc += 5;
                n.r[13] = n.r64(n.r[11] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[5] as u32).wrapping_sub(0x8), n.r[13]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5408; return;
                } else {
                    cur_pc = 0x802A5424;
                }
            }
            0x802A5424 => {
                cyc += 2;
                let b_taken = n.r[28] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A54E4; return;
                } else {
                    cur_pc = 0x802A542C;
                }
            }
            0x802A542C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A54E4; return;
                } else {
                    cur_pc = 0x802A5434;
                }
            }
            0x802A5434 => {
                cyc += 5;
                n.r[28] = 0xFFFFFFFF803C0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x3240)) as i32 as i64 as u64;
                n.r[28] = n.r32(n.r[28] as u32) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFF000000u64;
                cur_pc = 0x802A5444;
            }
            0x802A5444 => {
                cyc += 7;
                n.r[6] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFDu64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r[6] & n.r[13];
                n.r[6] = ((n.r[6] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[6] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5444; return; }
                    cur_pc = 0x802A5444;
                } else {
                    cur_pc = 0x802A5460;
                }
            }
            0x802A5460 => {
                cyc += 2;
                let b_taken = n.r[28] == 0u64;
                if b_taken {
                    cur_pc = 0x802A546C;
                } else {
                    cur_pc = 0x802A5468;
                }
            }
            0x802A5468 => {
                cyc += 2;
                n.w32((n.r[2] as u32).wrapping_sub(0x4), n.r[28] as u32);
                cur_pc = 0x802A546C;
            }
            0x802A546C => {
                cyc += 5;
                n.r[28] = 0xFFFFFFFF803C0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x324A)) as i32 as i64 as u64;
                n.r[28] = n.r8(n.r[28] as u32) as u64;
                let b_taken = n.r[28] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A54E4; return;
                } else {
                    cur_pc = 0x802A5480;
                }
            }
            0x802A5480 => {
                cyc += 7;
                n.r[6] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFDu64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r[6] & n.r[13];
                n.r[6] = ((n.r[6] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[6] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5480; return; }
                    cur_pc = 0x802A5480;
                } else {
                    cur_pc = 0x802A549C;
                }
            }
            0x802A549C => {
                cyc += 5;
                n.r[28] = 0xFFFFFFFF803C0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x3244)) as i32 as i64 as u64;
                n.r[28] = n.r32(n.r[28] as u32) as i32 as i64 as u64;
                let b_taken = n.r[28] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A54B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A54B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a54b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A54B0 => {
                cyc += 2;
                n.w32((n.r[2] as u32).wrapping_sub(0x4), n.r[28] as u32);
                cur_pc = 0x802A54B4;
            }
            0x802A54B4 => {
                cyc += 7;
                n.r[6] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFAu64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[28] = n.r[6] & n.r[13];
                n.r[28] = ((n.r[28] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[28] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A54B4; return; }
                    cur_pc = 0x802A54B4;
                } else {
                    cur_pc = 0x802A54D0;
                }
            }
            0x802A54D0 => {
                cyc += 6;
                n.r[28] = 0xFFFFFFFF803C0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x324B)) as i32 as i64 as u64;
                n.r[28] = n.r8(n.r[28] as u32) as u64;
                n.r[6] = n.r[6] | n.r[28];
                n.w32((n.r[2] as u32).wrapping_sub(0x8), n.r[6] as u32);
                cur_pc = 0x802A54E4;
            }
            0x802A54E4 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5340; return;
                } else {
                    cur_pc = 0x802A54F4;
                }
            }
            0x802A54F4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5510 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[4] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[10] = ((n.r[10] as u32) >> 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) >> 5) as i32 as i64 as u64;
                cur_pc = 0x802A554C;
            }
            0x802A554C => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A55B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5554; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5554(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5554 => {
                cyc += 4;
                n.r[12] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A55A8;
                } else {
                    cur_pc = 0x802A5564;
                }
            }
            0x802A5564 => {
                cyc += 4;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A55A8;
                } else {
                    cur_pc = 0x802A5574;
                }
            }
            0x802A5574 => {
                cyc += 4;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A55A8;
                } else {
                    cur_pc = 0x802A5584;
                }
            }
            0x802A5584 => {
                cyc += 4;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A55A8;
                } else {
                    cur_pc = 0x802A5594;
                }
            }
            0x802A5594 => {
                cyc += 4;
                n.r[2] = n.r16((n.r[9] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802A55A8;
                } else {
                    cur_pc = 0x802A55A4;
                }
            }
            0x802A55A4 => {
                cyc += 2;
                n.r[14] = n.r[2];
                cur_pc = 0x802A55A8;
            }
            0x802A55A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A554C; return;
                } else {
                    cur_pc = 0x802A55B0;
                }
            }
            0x802A55B0 => {
                cyc += 3;
                n.r[1] = 0xBB8u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A55CC;
                } else {
                    cur_pc = 0x802A55BC;
                }
            }
            0x802A55BC => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4411), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A55F4; return;
                } else {
                    cur_pc = 0x802A55CC;
                }
            }
            0x802A55CC => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[9] as u32) as u64;
                n.r[14] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x444E)) as i32 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[14] as u16);
                n.w8((n.r[1] as u32).wrapping_add(0x4411), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A55F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a55f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A55F4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5604 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF2EC)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFF2F4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[10] = ((n.r[10] as u32) >> 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) >> 5) as i32 as i64 as u64;
                cur_pc = 0x802A5640;
            }
            0x802A5640 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A56A4; return;
                } else {
                    cur_pc = 0x802A5648;
                }
            }
            0x802A5648 => {
                cyc += 4;
                n.r[12] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A569C; return;
                } else {
                    cur_pc = 0x802A5658;
                }
            }
            0x802A5658 => {
                cyc += 4;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A569C; return;
                } else {
                    cur_pc = 0x802A5668;
                }
            }
            0x802A5668 => {
                cyc += 4;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A569C; return;
                } else {
                    cur_pc = 0x802A5678;
                }
            }
            0x802A5678 => {
                cyc += 4;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A569C; return;
                } else {
                    cur_pc = 0x802A5688;
                }
            }
            0x802A5688 => {
                cyc += 4;
                n.r[2] = n.r16((n.r[9] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A569C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5698; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5698(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5698 => {
                cyc += 2;
                n.r[14] = n.r[2];
                cur_pc = 0x802A569C;
            }
            0x802A569C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5640; return;
                } else {
                    cur_pc = 0x802A56A4;
                }
            }
            0x802A56A4 => {
                cyc += 8;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[14] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFF304)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[14] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A56C4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x18C6)) as u64;
                n.r[3] = 0x6u64;
                cur_pc = 0x802A56D0;
            }
            0x802A56D0 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.multu(n.r[2] as u32, n.r[3] as u32);
                n.r[3] = 0xFFFFFFFF80300000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x5B90)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[3] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x444C), n.r[3] as u16);
                n.r[3] = n.r16((n.r[2] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4450), n.r[3] as u16);
                n.r[2] = n.r16((n.r[2] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5720(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5720 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4250)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4B50)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4B54)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5764 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x4B50)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[17] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[18] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x8), n.r[19] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0xC), n.r[30] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A57AC => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4B54)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A57C4u64;
                n.r[4] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A57DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a57c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A57C4 => {
                cyc += 6;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[4] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A57DC => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[12]);
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFF803C0000u64;
                n.r[6] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[5] as u32) >> 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x3250)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A5818;
            }
            0x802A5818 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802A5838;
                } else {
                    cur_pc = 0x802A5820;
                }
            }
            0x802A5820 => {
                cyc += 6;
                n.r[8] = n.r64(n.r[6] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[7] as u32).wrapping_sub(0x8), n.r[8]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5818; return; }
                    cur_pc = 0x802A5818;
                } else {
                    cur_pc = 0x802A5838;
                }
            }
            0x802A5838 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5858; return;
                } else {
                    cur_pc = 0x802A5840;
                }
            }
            0x802A5840 => {
                cyc += 6;
                n.r[8] = n.r16(n.r[6] as u32) as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[7] as u32).wrapping_sub(0x2), n.r[8] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5838; return; }
                    cur_pc = 0x802A5838;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5858; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5858(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5858 => {
                cyc += 8;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3250)) as i32 as i64 as u64;
                let b_taken = n.r[6] != 0u64;
                n.r[2] = n.r[7];
                if b_taken {
                    cur_pc = 0x802A5888;
                } else {
                    cur_pc = 0x802A5878;
                }
            }
            0x802A5878 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A5880u64;
                n.cycles = cyc; n.pc = 0x802A5E10; return;
            }
            0x802A5880 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5930; return;
                } else {
                    cur_pc = 0x802A5888;
                }
            }
            0x802A5888 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[6] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A58A4;
                } else {
                    cur_pc = 0x802A5894;
                }
            }
            0x802A5894 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A589Cu64;
                n.cycles = cyc; n.pc = 0x802A5AE0; return;
            }
            0x802A589C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5930; return;
                } else {
                    cur_pc = 0x802A58A4;
                }
            }
            0x802A58A4 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[6] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A58C0;
                } else {
                    cur_pc = 0x802A58B0;
                }
            }
            0x802A58B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A58B8u64;
                n.cycles = cyc; n.pc = 0x802A5B90; return;
            }
            0x802A58B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5930; return;
                } else {
                    cur_pc = 0x802A58C0;
                }
            }
            0x802A58C0 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[6] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A58DC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A58CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a58cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A58CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A58D4u64;
                n.cycles = cyc; n.pc = 0x802A5C5C; return;
            }
            0x802A58D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5930; return;
                } else {
                    cur_pc = 0x802A58DC;
                }
            }
            0x802A58DC => {
                cyc += 3;
                n.r[1] = 0x5u64;
                let b_taken = n.r[6] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A58F8;
                } else {
                    cur_pc = 0x802A58E8;
                }
            }
            0x802A58E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A58F0u64;
                n.cycles = cyc; n.pc = 0x802A5D34; return;
            }
            0x802A58F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5930; return;
                } else {
                    cur_pc = 0x802A58F8;
                }
            }
            0x802A58F8 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[6] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A5914;
                } else {
                    cur_pc = 0x802A5904;
                }
            }
            0x802A5904 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A590Cu64;
                n.cycles = cyc; n.pc = 0x802A5A2C; return;
            }
            0x802A590C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5930; return;
                } else {
                    cur_pc = 0x802A5914;
                }
            }
            0x802A5914 => {
                cyc += 3;
                n.r[1] = 0x6u64;
                let b_taken = n.r[6] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5930; return;
                } else {
                    cur_pc = 0x802A5920;
                }
            }
            0x802A5920 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A5928u64;
                n.cycles = cyc; n.pc = 0x802A5958; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5928(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5928 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802A5930;
                } else {
                    cur_pc = 0x802A5930;
                }
            }
            0x802A5930 => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = ((n.r[7] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5958 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                cur_pc = 0x802A5978;
            }
            0x802A5978 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5A08; return;
                } else {
                    cur_pc = 0x802A5980;
                }
            }
            0x802A5980 => {
                cyc += 4;
                n.r[8] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A59D4; return;
                } else {
                    cur_pc = 0x802A5990;
                }
            }
            0x802A5990 => {
                cyc += 17;
                n.r[9] = ((n.r[8] as u32) >> 8) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x38u64;
                n.r[9] = n.r[9] & 0x7u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = n.r[9] | n.r[10];
                n.w8(n.r[7] as u32, n.r[9] as u8);
                n.r[9] = n.r[8] & 0xFFu64;
                n.r[10] = n.r[9] & 0x38u64;
                n.r[9] = n.r[9] & 0x7u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = n.r[9] | n.r[10];
                n.w8((n.r[7] as u32).wrapping_add(0x1), n.r[9] as u8);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5978; return; }
                    cur_pc = 0x802A5978;
                } else {
                    n.cycles = cyc; n.pc = 0x802A59D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a59d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A59D4 => {
                cyc += 6;
                n.r[9] = n.r[8] & 0x1Fu64;
                n.r[8] = n.r[8] & 0x7FFFu64;
                n.r[8] = ((n.r[8] as u32) >> 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[10] = ((n.r[7] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A59E8;
            }
            0x802A59E8 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5978; return;
                } else {
                    cur_pc = 0x802A59F0;
                }
            }
            0x802A59F0 => {
                cyc += 6;
                n.r[11] = n.r16(n.r[10] as u32) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[7] as u32).wrapping_sub(0x2), n.r[11] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A59E8; return; }
                    cur_pc = 0x802A59E8;
                } else {
                    cur_pc = 0x802A5A08;
                }
            }
            0x802A5A08 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5A2C => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                cur_pc = 0x802A5A4C;
            }
            0x802A5A4C => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5ABC; return;
                } else {
                    cur_pc = 0x802A5A54;
                }
            }
            0x802A5A54 => {
                cyc += 4;
                n.r[8] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5A88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5A64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5a64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5A64 => {
                cyc += 9;
                n.r[9] = ((n.r[8] as u32) >> 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.w8(n.r[7] as u32, n.r[9] as u8);
                n.r[9] = n.r[8] & 0xFFu64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.w8((n.r[7] as u32).wrapping_add(0x1), n.r[9] as u8);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5A4C; return;
                } else {
                    cur_pc = 0x802A5A88;
                }
            }
            0x802A5A88 => {
                cyc += 6;
                n.r[9] = n.r[8] & 0x1Fu64;
                n.r[8] = n.r[8] & 0x7FFFu64;
                n.r[8] = ((n.r[8] as u32) >> 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[10] = ((n.r[7] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A5A9C;
            }
            0x802A5A9C => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5A4C; return;
                } else {
                    cur_pc = 0x802A5AA4;
                }
            }
            0x802A5AA4 => {
                cyc += 6;
                n.r[11] = n.r16(n.r[10] as u32) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[7] as u32).wrapping_sub(0x2), n.r[11] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5A9C; return; }
                    cur_pc = 0x802A5A9C;
                } else {
                    cur_pc = 0x802A5ABC;
                }
            }
            0x802A5ABC => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5AE0 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                cur_pc = 0x802A5B00;
            }
            0x802A5B00 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5B6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5B08; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5b08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5B08 => {
                cyc += 4;
                n.r[8] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802A5B38;
                } else {
                    cur_pc = 0x802A5B18;
                }
            }
            0x802A5B18 => {
                cyc += 8;
                n.r[9] = n.r[8] & 0xFFC0u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = n.r[8] & 0x3Fu64;
                n.r[8] = n.r[8] | n.r[9];
                n.w16(n.r[7] as u32, n.r[8] as u16);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5B00; return;
                } else {
                    cur_pc = 0x802A5B38;
                }
            }
            0x802A5B38 => {
                cyc += 6;
                n.r[9] = n.r[8] & 0x1Fu64;
                n.r[8] = n.r[8] & 0x7FFFu64;
                n.r[8] = ((n.r[8] as u32) >> 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[10] = ((n.r[7] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A5B4C;
            }
            0x802A5B4C => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5B00; return;
                } else {
                    cur_pc = 0x802A5B54;
                }
            }
            0x802A5B54 => {
                cyc += 6;
                n.r[11] = n.r16(n.r[10] as u32) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[7] as u32).wrapping_sub(0x2), n.r[11] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5B4C; return; }
                    cur_pc = 0x802A5B4C;
                } else {
                    cur_pc = 0x802A5B6C;
                }
            }
            0x802A5B6C => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5b90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5B90 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                cur_pc = 0x802A5BB0;
            }
            0x802A5BB0 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5C38; return;
                } else {
                    cur_pc = 0x802A5BB8;
                }
            }
            0x802A5BB8 => {
                cyc += 4;
                n.r[8] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802A5C04;
                } else {
                    cur_pc = 0x802A5BC8;
                }
            }
            0x802A5BC8 => {
                cyc += 15;
                n.r[9] = n.r[8] & 0x7800u64;
                n.r[10] = n.r[8] & 0x780u64;
                n.r[9] = ((n.r[9] as u32) << 17) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 13) as i32 as i64 as u64;
                n.r[9] = n.r[9] | n.r[10];
                n.r[10] = n.r[8] & 0x78u64;
                n.r[10] = ((n.r[10] as u32) << 9) as i32 as i64 as u64;
                n.r[9] = n.r[9] | n.r[10];
                n.r[10] = n.r[8] & 0x7u64;
                n.r[10] = ((n.r[10] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = n.r[9] | n.r[10];
                n.w32(n.r[7] as u32, n.r[9] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5BB0; return; }
                    cur_pc = 0x802A5BB0;
                } else {
                    cur_pc = 0x802A5C04;
                }
            }
            0x802A5C04 => {
                cyc += 6;
                n.r[9] = n.r[8] & 0x1Fu64;
                n.r[8] = n.r[8] & 0x7FE0u64;
                n.r[8] = ((n.r[8] as u32) >> 4) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[10] = ((n.r[7] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A5C18;
            }
            0x802A5C18 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5BB0; return; }
                    cur_pc = 0x802A5BB0;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5C20; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5c20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5C20 => {
                cyc += 6;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[7] as u32).wrapping_sub(0x4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5C18; return;
                } else {
                    cur_pc = 0x802A5C38;
                }
            }
            0x802A5C38 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5C5C => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                cur_pc = 0x802A5C7C;
            }
            0x802A5C7C => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5D10; return;
                } else {
                    cur_pc = 0x802A5C84;
                }
            }
            0x802A5C84 => {
                cyc += 4;
                n.r[8] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5CDC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5C94; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5c94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5C94 => {
                cyc += 18;
                n.r[9] = ((n.r[8] as u32) >> 8) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0xFEu64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[10] as u32) as u64;
                n.r[9] = n.r[9] & 0x1u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = n.r[9] | n.r[10];
                n.w16((n.r[7] as u32).wrapping_sub(0x4), n.r[9] as u16);
                n.r[9] = n.r[8] & 0xFEu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[9] as u32) as u64;
                n.r[8] = n.r[8] & 0x1u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = n.r[9] | n.r[8];
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[7] as u32).wrapping_sub(0x2), n.r[9] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5C7C; return;
                } else {
                    cur_pc = 0x802A5CDC;
                }
            }
            0x802A5CDC => {
                cyc += 6;
                n.r[9] = n.r[8] & 0x1Fu64;
                n.r[8] = n.r[8] & 0x7FE0u64;
                n.r[8] = ((n.r[8] as u32) >> 4) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[10] = ((n.r[7] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A5CF0;
            }
            0x802A5CF0 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5C7C; return;
                } else {
                    cur_pc = 0x802A5CF8;
                }
            }
            0x802A5CF8 => {
                cyc += 6;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[7] as u32).wrapping_sub(0x4), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5CF0; return; }
                    cur_pc = 0x802A5CF0;
                } else {
                    cur_pc = 0x802A5D10;
                }
            }
            0x802A5D10 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5d34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5D34 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                cur_pc = 0x802A5D54;
            }
            0x802A5D54 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5DEC; return;
                } else {
                    cur_pc = 0x802A5D5C;
                }
            }
            0x802A5D5C => {
                cyc += 4;
                n.r[8] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802A5DB8;
                } else {
                    cur_pc = 0x802A5D6C;
                }
            }
            0x802A5D6C => {
                cyc += 19;
                n.r[9] = ((n.r[8] as u32) >> 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[9] as u32) as u64;
                n.r[8] = n.r[8] & 0xFu64;
                n.r[8] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x7C00u64;
                n.r[11] = n.r[9] & 0x3E0u64;
                n.r[10] = ((n.r[10] as u32) << 17) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 14) as i32 as i64 as u64;
                n.r[10] = n.r[10] | n.r[11];
                n.r[11] = n.r[9] & 0x1Fu64;
                n.r[11] = ((n.r[11] as u32) << 11) as i32 as i64 as u64;
                n.r[10] = n.r[10] | n.r[11];
                n.r[10] = n.r[10] | n.r[8];
                n.w32(n.r[7] as u32, n.r[10] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5D54; return; }
                    cur_pc = 0x802A5D54;
                } else {
                    cur_pc = 0x802A5DB8;
                }
            }
            0x802A5DB8 => {
                cyc += 6;
                n.r[9] = n.r[8] & 0x1Fu64;
                n.r[8] = n.r[8] & 0x7FE0u64;
                n.r[8] = ((n.r[8] as u32) >> 4) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[10] = ((n.r[7] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A5DCC;
            }
            0x802A5DCC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5D54; return; }
                    cur_pc = 0x802A5D54;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5DD4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5dd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5DD4 => {
                cyc += 6;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[7] as u32).wrapping_sub(0x4), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5DCC; return;
                } else {
                    cur_pc = 0x802A5DEC;
                }
            }
            0x802A5DEC => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5E10 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.r[5] = ((n.r[5] as u32) >> 3) as i32 as i64 as u64;
                cur_pc = 0x802A5E28;
            }
            0x802A5E28 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802A5E48;
                } else {
                    cur_pc = 0x802A5E30;
                }
            }
            0x802A5E30 => {
                cyc += 6;
                n.r[6] = n.r64(n.r[4] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[7] as u32).wrapping_sub(0x8), n.r[6]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5E28; return; }
                    cur_pc = 0x802A5E28;
                } else {
                    cur_pc = 0x802A5E48;
                }
            }
            0x802A5E48 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5e60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5E60 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[10]);
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4B70)) as i32 as i64 as u64;
                n.r[10] = 0x10u64;
                cur_pc = 0x802A5E84;
            }
            0x802A5E84 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802A5EB4;
                } else {
                    cur_pc = 0x802A5E8C;
                }
            }
            0x802A5E8C => {
                cyc += 4;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x33)) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802A5EAC;
                } else {
                    cur_pc = 0x802A5E9C;
                }
            }
            0x802A5E9C => {
                cyc += 5;
                n.r[11] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0xE)) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x32), n.r[12] as u8);
                cur_pc = 0x802A5EAC;
            }
            0x802A5EAC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5E84; return; }
                    cur_pc = 0x802A5E84;
                } else {
                    cur_pc = 0x802A5EB4;
                }
            }
            0x802A5EB4 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5ED0 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[10]);
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4B70)) as i32 as i64 as u64;
                n.r[10] = 0x10u64;
                n.r[8] = 0x0u64;
                cur_pc = 0x802A5EF4;
            }
            0x802A5EF4 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5F18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5EFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5efc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5EFC => {
                cyc += 4;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x33)) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x802A5F10;
                } else {
                    cur_pc = 0x802A5F0C;
                }
            }
            0x802A5F0C => {
                cyc += 2;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802A5F10;
            }
            0x802A5F10 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5EF4; return;
                } else {
                    cur_pc = 0x802A5F18;
                }
            }
            0x802A5F18 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5F30 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802A5F34;
            }
            0x802A5F34 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4878), 0u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w32((n.r[1] as u32).wrapping_sub(0x4874), 0u32);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[1] as u32).wrapping_sub(0x4870), 0u64 as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4B70)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB770)) as i32 as i64 as u64;
                n.r[10] = 0x10u64;
                cur_pc = 0x802A5F70;
            }
            0x802A5F70 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A5F90; return;
                } else {
                    cur_pc = 0x802A5F78;
                }
            }
            0x802A5F78 => {
                cyc += 6;
                n.w8((n.r[8] as u32).wrapping_add(0x33), 0u64 as u8);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A5F70; return; }
                    cur_pc = 0x802A5F70;
                } else {
                    n.cycles = cyc; n.pc = 0x802A5F90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a5f90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A5F90 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A5FA8 => {
                cyc += 3;
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                cur_pc = 0x802A5FB0;
            }
            0x802A5FB0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[3] = n.r[3] & 0x20u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[3] == 0u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A5FD4;
                } else {
                    cur_pc = 0x802A5FC8;
                }
            }
            0x802A5FC8 => {
                cyc += 3;
                n.r[3] = 0xFFFFFFFF80210000u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFED00)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A5FDC;
                } else {
                    cur_pc = 0x802A5FD4;
                }
            }
            0x802A5FD4 => {
                cyc += 3;
                n.r[3] = 0xFFFFFFFF80220000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDD00)) as i32 as i64 as u64;
                cur_pc = 0x802A5FDC;
            }
            0x802A5FDC => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802A5FEC;
                } else {
                    cur_pc = 0x802A5FE8;
                }
            }
            0x802A5FE8 => {
                cyc += 2;
                n.r[3] = 0x0u64;
                cur_pc = 0x802A5FEC;
            }
            0x802A5FEC => {
                cyc += 9;
                n.r[4] = 0x1010u64;
                n.divu(n.r[3] as u32, n.r[4] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.lo;
                n.w32((n.r[1] as u32).wrapping_sub(0x4878), n.r[2] as u32);
                n.r[3] = n.lo;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A6014; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A6010; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

