// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802C7058 {
            if v_pc < 0x802C6818 {
                if v_pc < 0x802C63F0 {
                    if v_pc < 0x802C61C8 {
                        if v_pc >= 0x802C6000 && v_pc <= 0x802C6070 { f_802c6000(n); }
                        else                         if v_pc >= 0x802C6080 && v_pc <= 0x802C6110 { f_802c6080(n); }
                        else                         if v_pc >= 0x802C6120 && v_pc <= 0x802C61C0 { f_802c6120(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C61C8 && v_pc <= 0x802C6220 { f_802c61c8(n); }
                        else                         if v_pc >= 0x802C6230 && v_pc <= 0x802C6298 { f_802c6230(n); }
                        else                         if v_pc >= 0x802C62A4 && v_pc <= 0x802C633C { f_802c62a4(n); }
                        else                         if v_pc >= 0x802C634C && v_pc <= 0x802C63B4 { f_802c634c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C65F4 {
                        if v_pc >= 0x802C63F0 && v_pc <= 0x802C648C { f_802c63f0(n); }
                        else                         if v_pc >= 0x802C64A0 && v_pc <= 0x802C6538 { f_802c64a0(n); }
                        else                         if v_pc >= 0x802C6548 && v_pc <= 0x802C65AC { f_802c6548(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C65F4 && v_pc <= 0x802C6684 { f_802c65f4(n); }
                        else                         if v_pc >= 0x802C6698 && v_pc <= 0x802C6700 { f_802c6698(n); }
                        else                         if v_pc >= 0x802C670C && v_pc <= 0x802C67A0 { f_802c670c(n); }
                        else                         if v_pc >= 0x802C67B0 && v_pc <= 0x802C6808 { f_802c67b0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802C6C58 {
                    if v_pc < 0x802C6A0C {
                        if v_pc >= 0x802C6818 && v_pc <= 0x802C68B4 { f_802c6818(n); }
                        else                         if v_pc >= 0x802C68C4 && v_pc <= 0x802C6964 { f_802c68c4(n); }
                        else                         if v_pc >= 0x802C6970 && v_pc <= 0x802C69F8 { f_802c6970(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C6A0C && v_pc <= 0x802C6A9C { f_802c6a0c(n); }
                        else                         if v_pc >= 0x802C6AAC && v_pc <= 0x802C6B50 { f_802c6aac(n); }
                        else                         if v_pc >= 0x802C6B58 && v_pc <= 0x802C6BDC { f_802c6b58(n); }
                        else                         if v_pc >= 0x802C6BE8 && v_pc <= 0x802C6C10 { f_802c6be8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C6E38 {
                        if v_pc >= 0x802C6C58 && v_pc <= 0x802C6CE8 { f_802c6c58(n); }
                        else                         if v_pc >= 0x802C6CFC && v_pc <= 0x802C6D80 { f_802c6cfc(n); }
                        else                         if v_pc >= 0x802C6DAC && v_pc <= 0x802C6E20 { f_802c6dac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C6E38 && v_pc <= 0x802C6ED0 { f_802c6e38(n); }
                        else                         if v_pc >= 0x802C6EDC && v_pc <= 0x802C6F44 { f_802c6edc(n); }
                        else                         if v_pc >= 0x802C6F4C && v_pc <= 0x802C6FC4 { f_802c6f4c(n); }
                        else                         if v_pc >= 0x802C6FD8 && v_pc <= 0x802C6FFC { f_802c6fd8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802C7814 {
                if v_pc < 0x802C7400 {
                    if v_pc < 0x802C71FC {
                        if v_pc >= 0x802C7058 && v_pc <= 0x802C70D4 { f_802c7058(n); }
                        else                         if v_pc >= 0x802C70E8 && v_pc <= 0x802C7148 { f_802c70e8(n); }
                        else                         if v_pc >= 0x802C7198 && v_pc <= 0x802C71EC { f_802c7198(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C71FC && v_pc <= 0x802C7290 { f_802c71fc(n); }
                        else                         if v_pc >= 0x802C7298 && v_pc <= 0x802C72C4 { f_802c7298(n); }
                        else                         if v_pc >= 0x802C72D0 && v_pc <= 0x802C7358 { f_802c72d0(n); }
                        else                         if v_pc >= 0x802C7368 && v_pc <= 0x802C73B4 { f_802c7368(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C75B0 {
                        if v_pc >= 0x802C7400 && v_pc <= 0x802C7484 { f_802c7400(n); }
                        else                         if v_pc >= 0x802C7488 && v_pc <= 0x802C74F0 { f_802c7488(n); }
                        else                         if v_pc >= 0x802C7514 && v_pc <= 0x802C75AC { f_802c7514(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C75B0 && v_pc <= 0x802C7640 { f_802c75b0(n); }
                        else                         if v_pc >= 0x802C7644 && v_pc <= 0x802C76A4 { f_802c7644(n); }
                        else                         if v_pc >= 0x802C76D0 && v_pc <= 0x802C7764 { f_802c76d0(n); }
                        else                         if v_pc >= 0x802C7774 && v_pc <= 0x802C7804 { f_802c7774(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802C7C38 {
                    if v_pc < 0x802C79D8 {
                        if v_pc >= 0x802C7814 && v_pc <= 0x802C78A4 { f_802c7814(n); }
                        else                         if v_pc >= 0x802C78BC && v_pc <= 0x802C7940 { f_802c78bc(n); }
                        else                         if v_pc >= 0x802C7948 && v_pc <= 0x802C79D0 { f_802c7948(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C79D8 && v_pc <= 0x802C7A7C { f_802c79d8(n); }
                        else                         if v_pc >= 0x802C7A84 && v_pc <= 0x802C7B0C { f_802c7a84(n); }
                        else                         if v_pc >= 0x802C7B1C && v_pc <= 0x802C7BB0 { f_802c7b1c(n); }
                        else                         if v_pc >= 0x802C7BC0 && v_pc <= 0x802C7C34 { f_802c7bc0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C7E70 {
                        if v_pc >= 0x802C7C38 && v_pc <= 0x802C7CA0 { f_802c7c38(n); }
                        else                         if v_pc >= 0x802C7CB0 && v_pc <= 0x802C7D48 { f_802c7cb0(n); }
                        else                         if v_pc >= 0x802C7D5C && v_pc <= 0x802C7DFC { f_802c7d5c(n); }
                        else                         if v_pc >= 0x802C7E00 && v_pc <= 0x802C7E58 { f_802c7e00(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C7E70 && v_pc <= 0x802C7EFC { f_802c7e70(n); }
                        else                         if v_pc >= 0x802C7F08 && v_pc <= 0x802C7F28 { f_802c7f08(n); }
                        else                         if v_pc >= 0x802C7F58 && v_pc <= 0x802C7FD8 { f_802c7f58(n); }
                        else                         if v_pc >= 0x802C7FE0 && v_pc <= 0x802C7FE0 { f_802c7fe0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802C6000 || nxt > 0x802C7FE0 { return; }
    }
}

pub fn f_802c6000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6000 => {
                cyc += 6;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C37), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6080; return;
                } else {
                    cur_pc = 0x802C6018;
                }
            }
            0x802C6018 => {
                cyc += 6;
                n.r[3] = 0x2u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[3] as u8);
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C39), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6080; return;
                } else {
                    cur_pc = 0x802C6030;
                }
            }
            0x802C6030 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6038u64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802C6038 => {
                cyc += 5;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[31] = 0xFFFFFFFF802C604Cu64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802C604C => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7C30), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802C6060u64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            0x802C6060 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6068u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802C6068 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6080; return;
                } else {
                    cur_pc = 0x802C6070;
                }
            }
            0x802C6070 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C36), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C37), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802C6080; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6080(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6080 => {
                cyc += 29;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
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
                cur_pc = 0x802C60F0;
            }
            0x802C60F0 => {
                cyc += 3;
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802C60FCu64;
                n.r[5] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802C60FC => {
                cyc += 3;
                n.r[5] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[5] == 0u64;
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6120; return;
                } else {
                    cur_pc = 0x802C6108;
                }
            }
            0x802C6108 => {
                cyc += 2;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6120; return;
                } else {
                    cur_pc = 0x802C6110;
                }
            }
            0x802C6110 => {
                cyc += 4;
                n.r[5] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3F), n.r[5] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6128; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C6120; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6120(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6120 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3F), 0u64 as u8);
                cur_pc = 0x802C6128;
            }
            0x802C6128 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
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
            0x802C617C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[23]);
                n.r[23] = 0xFFFFFFFF80370000u64;
                n.r[23] = n.r8((n.r[23] as u32).wrapping_add(0xC35)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[23] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C61DC; return;
                } else {
                    cur_pc = 0x802C6198;
                }
            }
            0x802C6198 => {
                cyc += 4;
                n.r[23] = 0xFFFFFFFF80370000u64;
                n.r[23] = n.r8((n.r[23] as u32).wrapping_add(0xC2D)) as i8 as i64 as u64;
                let b_taken = n.r[23] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C61DC; return;
                } else {
                    cur_pc = 0x802C61A8;
                }
            }
            0x802C61A8 => {
                cyc += 3;
                n.r[23] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[23] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C61C8; return;
                } else {
                    cur_pc = 0x802C61B4;
                }
            }
            0x802C61B4 => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                let b_taken = (n.r[23] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C61D8; return;
                } else {
                    cur_pc = 0x802C61C0;
                }
            }
            0x802C61C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[23] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C61D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C61C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c61c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C61C8 => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = (n.r[23] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802C61D8;
                } else {
                    cur_pc = 0x802C61D4;
                }
            }
            0x802C61D4 => {
                cyc += 2;
                n.r[23] = 0x0u64;
                cur_pc = 0x802C61D8;
            }
            0x802C61D8 => {
                cyc += 2;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[23] as u16);
                cur_pc = 0x802C61DC;
            }
            0x802C61DC => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C61F0 => {
                cyc += 2;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                cur_pc = 0x802C61F4;
            }
            0x802C61F4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[1] = 0x1u64;
                cur_pc = 0x802C6200;
            }
            0x802C6200 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                let b_taken = n.r[2] == n.r[1];
                n.w8((n.r[28] as u32).wrapping_add(0xA2), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6230; return;
                } else {
                    cur_pc = 0x802C620C;
                }
            }
            0x802C620C => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6230; return;
                } else {
                    cur_pc = 0x802C6218;
                }
            }
            0x802C6218 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6230; return;
                } else {
                    cur_pc = 0x802C6220;
                }
            }
            0x802C6220 => {
                cyc += 4;
                n.r[2] = 0x9u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C41), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C624C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C6230; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6230(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6230 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C41)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C624C;
                } else {
                    cur_pc = 0x802C6240;
                }
            }
            0x802C6240 => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C41), n.r[2] as u8);
                cur_pc = 0x802C624C;
            }
            0x802C624C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C40)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C6268;
                } else {
                    cur_pc = 0x802C625C;
                }
            }
            0x802C625C => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C40), n.r[2] as u8);
                cur_pc = 0x802C6268;
            }
            0x802C6268 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x802C6278;
                } else {
                    cur_pc = 0x802C6274;
                }
            }
            0x802C6274 => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[1];
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    cur_pc = 0x802C6284;
                } else {
                    cur_pc = 0x802C627C;
                }
            }
            0x802C6278 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802C627C;
            }
            0x802C627C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7C20), 0u32);
                if b_taken {
                    cur_pc = 0x802C6298;
                } else {
                    cur_pc = 0x802C6284;
                }
            }
            0x802C6284 => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7C20)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7C20), n.r[3] as u32);
                cur_pc = 0x802C6298;
            }
            0x802C6298 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[2] != n.r[1];
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C62AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C62A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c62a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C62A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7C24), 0u32);
                if b_taken {
                    cur_pc = 0x802C62C0;
                } else {
                    cur_pc = 0x802C62AC;
                }
            }
            0x802C62AC => {
                cyc += 6;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7C24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7C24), n.r[3] as u32);
                cur_pc = 0x802C62C0;
            }
            0x802C62C0 => {
                cyc += 9;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7C14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3E), 0u64 as u8);
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C63F0; return;
                } else {
                    cur_pc = 0x802C62E4;
                }
            }
            0x802C62E4 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C63F0; return;
                } else {
                    cur_pc = 0x802C62F4;
                }
            }
            0x802C62F4 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C63F0; return;
                } else {
                    cur_pc = 0x802C62FC;
                }
            }
            0x802C62FC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C3D)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C631C;
                } else {
                    cur_pc = 0x802C630C;
                }
            }
            0x802C630C => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3D), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C63F0; return;
                } else {
                    cur_pc = 0x802C631C;
                }
            }
            0x802C631C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1C)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C634C; return;
                } else {
                    cur_pc = 0x802C632C;
                }
            }
            0x802C632C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1A)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C634C; return;
                } else {
                    cur_pc = 0x802C633C;
                }
            }
            0x802C633C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1B)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C63F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C634C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c634c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C634C => {
                cyc += 4;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C63AC;
                } else {
                    cur_pc = 0x802C635C;
                }
            }
            0x802C635C => {
                cyc += 20;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[28] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w32((n.r[28] as u32).wrapping_add(0x40), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), n.r[3] as u32);
                n.r[3] = 0x1Eu64;
                n.w32((n.r[28] as u32).wrapping_add(0x28), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x30), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0x96), n.r[3] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x97), n.r[3] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x98), n.r[3] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3E), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C63F0; return;
                } else {
                    cur_pc = 0x802C63AC;
                }
            }
            0x802C63AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C63B4u64;
                n.cycles = cyc; n.pc = 0x802C6FD8; return;
            }
            0x802C63B4 => {
                cyc += 16;
                n.r[3] = 0x1u64;
                n.w32((n.r[28] as u32).wrapping_add(0x40), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x28), n.r[22] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x2C), n.r[22] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x30), n.r[22] as u32);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[28] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3E), n.r[3] as u8);
                n.cycles = cyc; n.pc = 0x802C63F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c63f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C63F0 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C64E0; return;
                } else {
                    cur_pc = 0x802C6400;
                }
            }
            0x802C6400 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802C6418;
                } else {
                    cur_pc = 0x802C640C;
                }
            }
            0x802C640C => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C64E0; return;
                } else {
                    cur_pc = 0x802C6418;
                }
            }
            0x802C6418 => {
                cyc += 6;
                n.r[2] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6430u64;
                n.r[2] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C6430 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6440u64;
                n.r[2] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C6440 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[3] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802C645Cu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C645C => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C6478u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C6478 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C648Cu64;
                n.r[3] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C648C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C64A0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c64a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C64A0 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C64B8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802C64B8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C64CCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C64CC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C64E0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C64E0 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x9E)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C6504;
                } else {
                    cur_pc = 0x802C64EC;
                }
            }
            0x802C64EC => {
                cyc += 6;
                n.r[3] = 0x3u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[3] as u8);
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C39), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C66E0; return;
                } else {
                    cur_pc = 0x802C6504;
                }
            }
            0x802C6504 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C43)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6590; return;
                } else {
                    cur_pc = 0x802C6518;
                }
            }
            0x802C6518 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C66E0; return;
                } else {
                    cur_pc = 0x802C6528;
                }
            }
            0x802C6528 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6538u64;
                n.r[2] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C6538 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6548u64;
                n.r[2] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6548(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6548 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA2)) as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[2] != n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802C6560;
                } else {
                    cur_pc = 0x802C6558;
                }
            }
            0x802C6558 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x26B0));
                if b_taken {
                    cur_pc = 0x802C656C;
                } else {
                    cur_pc = 0x802C6560;
                }
            }
            0x802C6560 => {
                cyc += 4;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                cur_pc = 0x802C656C;
            }
            0x802C656C => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.fpu_swc1(0, (n.r[1] as u32).wrapping_add(0x7C28));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0x1u64;
                n.fpu_swc1(0, (n.r[1] as u32).wrapping_add(0x7C2C));
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C66E0; return;
                } else {
                    cur_pc = 0x802C6590;
                }
            }
            0x802C6590 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C66E0; return;
                } else {
                    cur_pc = 0x802C659C;
                }
            }
            0x802C659C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C39)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C66E0; return;
                } else {
                    cur_pc = 0x802C65AC;
                }
            }
            0x802C65AC => {
                cyc += 18;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[28] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x8), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0xC), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x10), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x14), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x20), n.r[2] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x24), n.r[2] as u32);
                n.r[2] = 0x6u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[3] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802C65F4u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c65f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C65F4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6604u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C6604 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6614u64;
                n.r[2] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C6614 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6624u64;
                n.r[2] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C6624 => {
                cyc += 4;
                n.r[20] = n.r8((n.r[28] as u32).wrapping_add(0xA2)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[20] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C66AC; return;
                } else {
                    cur_pc = 0x802C6634;
                }
            }
            0x802C6634 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802C6648u64;
                n.r[3] = 0x4u64;
                n.cycles = cyc; n.pc = 0x8029FC74; return;
            }
            0x802C6648 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x1Eu64;
                n.r[31] = 0xFFFFFFFF802C665Cu64;
                n.r[3] = 0x6u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802C665C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802C6670u64;
                n.r[3] = 0x32u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C6670 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802C6684u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C6684 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802C6698u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6698(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6698 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802C66ACu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C66AC => {
                cyc += 4;
                n.r[20] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = if (n.r[20] as i64) < (151i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[20] as i64) < (-100i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802C66D0;
                } else {
                    cur_pc = 0x802C66BC;
                }
            }
            0x802C66BC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802C66D8;
                } else {
                    cur_pc = 0x802C66C4;
                }
            }
            0x802C66C4 => {
                cyc += 3;
                n.r[20] = 0xFFFFFFFFFFFFFF9Cu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[20] as u16);
                if b_taken {
                    cur_pc = 0x802C66D8;
                } else {
                    cur_pc = 0x802C66D0;
                }
            }
            0x802C66D0 => {
                cyc += 3;
                n.r[20] = 0x96u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[20] as u16);
                cur_pc = 0x802C66D8;
            }
            0x802C66D8 => {
                cyc += 3;
                n.r[2] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                cur_pc = 0x802C66E0;
            }
            0x802C66E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C66E8u64;
                n.cycles = cyc; n.pc = 0x802C70E8; return;
            }
            0x802C66E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C66F0u64;
                n.cycles = cyc; n.pc = 0x802C7354; return;
            }
            0x802C66F0 => {
                cyc += 4;
                n.r[21] = n.r8((n.r[28] as u32).wrapping_add(0xA2)) as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[21] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C67B0; return;
                } else {
                    cur_pc = 0x802C6700;
                }
            }
            0x802C6700 => {
                cyc += 3;
                n.r[21] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C67B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C670C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c670c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C670C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x7Du64;
                n.r[31] = 0xFFFFFFFF802C6720u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802C6720 => {
                cyc += 33;
                n.r[21] = 0x14u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x741C), n.r[21] as u8);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[21] = 0x320u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), n.r[21] as u32);
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x28E4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x22E0)) as i32 as i64 as u64;
                n.r[21] = 0x0u64;
                n.r[11] = ((n.r[11] as u32) << 11) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 11) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 11) as i32 as i64 as u64;
                n.r[13] = n.r[13];
                n.r[12] = n.r[12];
                n.r[11] = n.r[11];
                n.r[21] = n.r[21];
                n.r[9] = n.r[9];
                n.r[8] = n.r[8];
                n.r[7] = 0x0u64;
                n.r[10] = 0x0u64;
                n.r[14] = 0u64;
                n.r[15] = 0u64;
                n.r[16] = 0u64;
                n.r[17] = 0u64;
                cur_pc = 0x802C67A0;
            }
            0x802C67A0 => {
                cyc += 4;
                n.r[18] = 0u64;
                n.r[19] = 0u64;
                n.r[31] = 0xFFFFFFFF802C67B0u64;
                n.r[20] = 0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c67b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C67B0 => {
                cyc += 4;
                n.r[21] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[21] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C67EC;
                } else {
                    cur_pc = 0x802C67C0;
                }
            }
            0x802C67C0 => {
                cyc += 2;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C692C; return;
                } else {
                    cur_pc = 0x802C67C8;
                }
            }
            0x802C67C8 => {
                cyc += 2;
                let b_taken = n.r[21] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6B08; return;
                } else {
                    cur_pc = 0x802C67D0;
                }
            }
            0x802C67D0 => {
                cyc += 2;
                let b_taken = n.r[21] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6A74; return;
                } else {
                    cur_pc = 0x802C67D8;
                }
            }
            0x802C67D8 => {
                cyc += 2;
                let b_taken = n.r[21] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6A74; return;
                } else {
                    cur_pc = 0x802C67E0;
                }
            }
            0x802C67E0 => {
                cyc += 2;
                let b_taken = n.r[21] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C68B4; return;
                } else {
                    cur_pc = 0x802C67E8;
                }
            }
            0x802C67E8 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802C67E8); return;
            }
            0x802C67EC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C67FCu64;
                n.r[2] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802C67FC => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C6808;
                }
            }
            0x802C6808 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6818u64;
                n.r[2] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6818(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6818 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C6824;
                }
            }
            0x802C6824 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C6840u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C6840 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802C6854u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C6854 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802C6868u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C6868 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802C6884u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802C6884 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802C6898u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C6898 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802C68ACu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C68AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C68B4;
                }
            }
            0x802C68B4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x7C4A)) as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C691C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C68C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c68c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C68C4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C68D4u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802C68D4 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C691C;
                } else {
                    cur_pc = 0x802C68E0;
                }
            }
            0x802C68E0 => {
                cyc += 16;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[28] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w32((n.r[28] as u32).wrapping_add(0x40), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), n.r[3] as u32);
                n.r[3] = 0xFFFFFFFFFFFFFB50u64;
                n.w32((n.r[28] as u32).wrapping_add(0x28), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x30), n.r[3] as u32);
                n.w8((n.r[1] as u32).wrapping_add(0x7C4A), 0u64 as u8);
                cur_pc = 0x802C691C;
            }
            0x802C691C => {
                cyc += 4;
                n.r[2] = 0xAu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3D), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C692C;
                }
            }
            0x802C692C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C693Cu64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802C693C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C6948;
                }
            }
            0x802C6948 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6958u64;
                n.r[2] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802C6958 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C6964;
                }
            }
            0x802C6964 => {
                cyc += 3;
                n.r[20] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[20] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C698C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C6970; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6970(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6970 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802C6984u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C6984 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C69A0;
                } else {
                    cur_pc = 0x802C698C;
                }
            }
            0x802C698C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802C69A0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C69A0 => {
                cyc += 3;
                n.r[21] = 0x10u64;
                let b_taken = (n.r[20] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802C69B0;
                } else {
                    cur_pc = 0x802C69AC;
                }
            }
            0x802C69AC => {
                cyc += 2;
                n.r[20] = (0u32.wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C69B0;
            }
            0x802C69B0 => {
                cyc += 6;
                n.divu(n.r[20] as u32, n.r[21] as u32);
                n.r[20] = n.lo;
                n.r[20] = n.lo;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802C69CC;
                } else {
                    cur_pc = 0x802C69C8;
                }
            }
            0x802C69C8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C69C8); return;
            }
            0x802C69CC => {
                cyc += 4;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[3] = n.r[20];
                n.r[31] = 0xFFFFFFFF802C69DCu64;
                n.r[2] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C69DC => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802C69F8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802C69F8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802C6A0Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6a0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6A0C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802C6A20u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C6A20 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6A30u64;
                n.r[2] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802C6A30 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_add(0x7C32)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7C32), n.r[9] as u16);
                let b_taken = n.r[9] == n.r[5];
                if b_taken {
                    cur_pc = 0x802C6A6C;
                } else {
                    cur_pc = 0x802C6A48;
                }
            }
            0x802C6A48 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[5] = 0x5Au64;
                if b_taken {
                    cur_pc = 0x802C6A5C;
                } else {
                    cur_pc = 0x802C6A50;
                }
            }
            0x802C6A50 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[9] != n.r[1];
                n.r[5] = 0x5Bu64;
                if b_taken {
                    cur_pc = 0x802C6A6C;
                } else {
                    cur_pc = 0x802C6A5C;
                }
            }
            0x802C6A5C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6A6Cu64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802C6A6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C6A74;
                }
            }
            0x802C6A74 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[21] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6B08; return;
                } else {
                    cur_pc = 0x802C6A80;
                }
            }
            0x802C6A80 => {
                cyc += 7;
                n.r[2] = 0xAu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3D), n.r[2] as u8);
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1C)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6ABC; return;
                } else {
                    cur_pc = 0x802C6A9C;
                }
            }
            0x802C6A9C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1A)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6ABC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C6AAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6aac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6AAC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1B)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C6B08;
                } else {
                    cur_pc = 0x802C6ABC;
                }
            }
            0x802C6ABC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6AC4u64;
                n.cycles = cyc; n.pc = 0x802C6FD8; return;
            }
            0x802C6AC4 => {
                cyc += 18;
                n.r[3] = 0x1u64;
                n.w32((n.r[28] as u32).wrapping_add(0x40), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x28), n.r[22] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x2C), n.r[22] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x30), n.r[22] as u32);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0x1u64;
                n.w32((n.r[28] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3E), n.r[3] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                cur_pc = 0x802C6B08;
            }
            0x802C6B08 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6B18u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C6B18 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6B28u64;
                n.r[2] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C6B28 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.r[31] = 0xFFFFFFFF802C6B3Cu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C6B3C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802C6B50u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C6B50 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6B58u64;
                n.cycles = cyc; n.pc = 0x802C7864; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6b58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6B58 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x7C39)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802C6BDC;
                } else {
                    cur_pc = 0x802C6B68;
                }
            }
            0x802C6B68 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x7C40)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C6B78;
                }
            }
            0x802C6B78 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x7C41)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C6B88;
                }
            }
            0x802C6B88 => {
                cyc += 4;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x9F)) as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C6B98;
                }
            }
            0x802C6B98 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6BA0u64;
                n.cycles = cyc; n.pc = 0x802C770C; return;
            }
            0x802C6BA0 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C44)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6C58; return;
                } else {
                    cur_pc = 0x802C6BB4;
                }
            }
            0x802C6BB4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C42)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C6BC4;
                }
            }
            0x802C6BC4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1D)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6C58; return;
                } else {
                    cur_pc = 0x802C6BD4;
                }
            }
            0x802C6BD4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    cur_pc = 0x802C6BDC;
                }
            }
            0x802C6BDC => {
                cyc += 3;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x9C)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6C10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C6BE8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6be8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6BE8 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = if (n.r[3] as i64) < (21i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802C6BFC;
                } else {
                    cur_pc = 0x802C6BF8;
                }
            }
            0x802C6BF8 => {
                cyc += 2;
                n.r[3] = 0x14u64;
                cur_pc = 0x802C6BFC;
            }
            0x802C6BFC => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (-20i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802C6C0C;
                } else {
                    cur_pc = 0x802C6C08;
                }
            }
            0x802C6C08 => {
                cyc += 2;
                n.r[3] = 0xFFFFFFFFFFFFFFECu64;
                cur_pc = 0x802C6C0C;
            }
            0x802C6C0C => {
                cyc += 2;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                cur_pc = 0x802C6C10;
            }
            0x802C6C10 => {
                cyc += 18;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.w32((n.r[28] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w32((n.r[28] as u32).wrapping_add(0x40), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), n.r[3] as u32);
                n.r[3] = 0x14Au64;
                n.w32((n.r[28] as u32).wrapping_add(0x28), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x30), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0x96), n.r[3] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x97), n.r[3] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0x98), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6D68; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C6C58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6c58(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6C58 => {
                cyc += 32;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C45), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C44), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C47), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C46), 0u64 as u8);
                n.r[3] = 0x14u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C40), n.r[3] as u8);
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C4A), n.r[3] as u8);
                n.r[3] = 0x4u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[3] as u8);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.w32((n.r[28] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[28] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[28] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w32((n.r[28] as u32).wrapping_add(0x40), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), n.r[3] as u32);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[28] as u32).wrapping_add(0x30), 0u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6CD8u64;
                n.r[2] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C6CD8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6CE8u64;
                n.r[2] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802C6CE8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802C6CFCu64;
                n.r[3] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6cfc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6CFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802C6D10u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C6D10 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802C6D24u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C6D24 => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C6D40u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C6D40 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802C6D54u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C6D54 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x5Cu64;
                n.r[31] = 0xFFFFFFFF802C6D68u64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802C6D68 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6D70u64;
                n.cycles = cyc; n.pc = 0x802C7544; return;
            }
            0x802C6D70 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6D78u64;
                n.cycles = cyc; n.pc = 0x802C6DAC; return;
            }
            0x802C6D78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6D80u64;
                n.cycles = cyc; n.pc = 0x802C6ECC; return;
            }
            0x802C6D80 => {
                cyc += 11;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C43), n.r[2] as u8);
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC1D)) as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_add(0x7C42), n.r[2] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6dac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6DAC => {
                cyc += 2;
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                cur_pc = 0x802C6DB0;
            }
            0x802C6DB0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802C6DCC;
                } else {
                    cur_pc = 0x802C6DC0;
                }
            }
            0x802C6DC0 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C6DDC;
                } else {
                    cur_pc = 0x802C6DCC;
                }
            }
            0x802C6DCC => {
                cyc += 4;
                n.r[2] = 0x1Eu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C4B), n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x802C6DF8;
                } else {
                    cur_pc = 0x802C6DDC;
                }
            }
            0x802C6DDC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C4B)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C6DF8;
                } else {
                    cur_pc = 0x802C6DEC;
                }
            }
            0x802C6DEC => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C4B), n.r[2] as u8);
                cur_pc = 0x802C6DF8;
            }
            0x802C6DF8 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6EBC; return;
                } else {
                    cur_pc = 0x802C6E04;
                }
            }
            0x802C6E04 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6EBC; return;
                } else {
                    cur_pc = 0x802C6E10;
                }
            }
            0x802C6E10 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C4B)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6EBC; return;
                } else {
                    cur_pc = 0x802C6E20;
                }
            }
            0x802C6E20 => {
                cyc += 6;
                n.r[2] = 0x5u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C6E38u64;
                n.r[2] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6e38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6E38 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C6E54u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C6E54 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802C6E68u64;
                n.r[3] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C6E68 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802C6E7Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802C6E7C => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802C6E94u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802C6E94 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802C6EA8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802C6EA8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802C6EBCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802C6EBC => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C6ECC => {
                cyc += 2;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                cur_pc = 0x802C6ED0;
            }
            0x802C6ED0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6EEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C6EE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6edc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6EDC => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                cur_pc = 0x802C6EE0;
            }
            0x802C6EE0 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x802C6F04;
                } else {
                    cur_pc = 0x802C6EEC;
                }
            }
            0x802C6EEC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C1C)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802C6F04;
                } else {
                    cur_pc = 0x802C6EFC;
                }
            }
            0x802C6EFC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6F04u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802C6F04 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x7C3E)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6F7C; return;
                } else {
                    cur_pc = 0x802C6F14;
                }
            }
            0x802C6F14 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802C6F2C;
                } else {
                    cur_pc = 0x802C6F24;
                }
            }
            0x802C6F24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6F2Cu64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802C6F2C => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6F4C; return;
                } else {
                    cur_pc = 0x802C6F3C;
                }
            }
            0x802C6F3C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6F4C; return;
                } else {
                    cur_pc = 0x802C6F44;
                }
            }
            0x802C6F44 => {
                cyc += 2;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C6FC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C6F4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6f4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6F4C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C1C)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802C6FC4;
                } else {
                    cur_pc = 0x802C6F5C;
                }
            }
            0x802C6F5C => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0xFu64;
                n.r[31] = 0xFFFFFFFF802C6F74u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7C1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802C6F74 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C6FC4;
                } else {
                    cur_pc = 0x802C6F7C;
                }
            }
            0x802C6F7C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802C6FA4;
                } else {
                    cur_pc = 0x802C6F8C;
                }
            }
            0x802C6F8C => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802C6FA4u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7C18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802C6FA4 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C1C)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802C6FC4;
                } else {
                    cur_pc = 0x802C6FB4;
                }
            }
            0x802C6FB4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C6FBCu64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802C6FBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C6FC4;
                } else {
                    cur_pc = 0x802C6FC4;
                }
            }
            0x802C6FC4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c6fd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C6FD8 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x440C));
                n.mult(n.r[12] as i32, n.r[10] as i32);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C10)) as i32 as i64 as u64;
                cur_pc = 0x802C6FFC;
            }
            0x802C6FFC => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[12] = n.lo;
                n.mult(n.r[10] as i32, n.r[10] as i32);
                n.r[10] = n.r32((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = n.lo;
                n.fpu_mtc1(2, n.r[13] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[13] = n.fpu_mfc1(0);
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x440C));
                n.r[1] = if (n.r[3] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                n.r[22] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.mult(n.r[12] as i32, n.r[10] as i32);
                n.r[12] = n.lo;
                n.cycles = cyc; n.pc = 0x802C7058; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7058(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7058 => {
                cyc += 10;
                n.mult(n.r[10] as i32, n.r[10] as i32);
                n.r[13] = n.lo;
                n.fpu_mtc1(2, n.r[13] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[13] = n.fpu_mfc1(0);
                cur_pc = 0x802C707C;
            }
            0x802C707C => {
                cyc += 3;
                n.r[23] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.r[22] = ((n.r[22] as u32).wrapping_sub(n.r[23] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C70D0;
                } else {
                    cur_pc = 0x802C7088;
                }
            }
            0x802C7088 => {
                cyc += 15;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7C14)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[4] = 0x1Eu64;
                n.multu(n.r[3] as u32, n.r[4] as u32);
                n.r[3] = n.lo;
                n.divu(n.r[3] as u32, n.r[5] as u32);
                n.r[3] = n.lo;
                n.r[3] = n.lo;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802C70C8;
                } else {
                    cur_pc = 0x802C70C4;
                }
            }
            0x802C70C4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C70C4); return;
            }
            0x802C70C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C70D4;
                } else {
                    cur_pc = 0x802C70D0;
                }
            }
            0x802C70D0 => {
                cyc += 2;
                n.r[3] = 0x1Eu64;
                cur_pc = 0x802C70D4;
            }
            0x802C70D4 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[22] = ((n.r[22] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c70e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C70E8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C710Cu64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC0BC; return;
            }
            0x802C710C => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C71EC; return;
                } else {
                    cur_pc = 0x802C7114;
                }
            }
            0x802C7114 => {
                cyc += 7;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x4404)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C71EC; return;
                } else {
                    cur_pc = 0x802C7130;
                }
            }
            0x802C7130 => {
                cyc += 4;
                n.r[8] = ((n.r[5] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[8] as i64) < (3000i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7198; return;
                } else {
                    cur_pc = 0x802C7140;
                }
            }
            0x802C7140 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C71EC; return;
                } else {
                    cur_pc = 0x802C7148;
                }
            }
            0x802C7148 => {
                cyc += 20;
                n.r[2] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.w32((n.r[28] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w32((n.r[28] as u32).wrapping_add(0x40), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), n.r[3] as u32);
                n.r[3] = 0x0u64;
                n.w32((n.r[28] as u32).wrapping_add(0x28), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x30), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0x96), n.r[3] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x97), n.r[3] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0x98), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C71EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7198; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7198(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7198 => {
                cyc += 22;
                n.r[2] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[28] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w32((n.r[28] as u32).wrapping_add(0x40), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), n.r[3] as u32);
                n.r[3] = 0x1Eu64;
                n.w32((n.r[28] as u32).wrapping_add(0x28), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x30), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0x96), n.r[3] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x97), n.r[3] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x98), n.r[3] as u8);
                n.w8((n.r[1] as u32).wrapping_add(0x7C3E), n.r[3] as u8);
                cur_pc = 0x802C71EC;
            }
            0x802C71EC => {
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

pub fn f_802c71fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C71FC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[10]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x90), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x98), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0xA0), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0xA8), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                cur_pc = 0x802C727C;
            }
            0x802C727C => {
                cyc += 5;
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                n.w8((n.r[1] as u32).wrapping_add(0x7C49), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802C7290u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC0BC; return;
            }
            0x802C7290 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C72D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7298; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7298(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7298 => {
                cyc += 7;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x4404)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C72D0; return;
                } else {
                    cur_pc = 0x802C72B4;
                }
            }
            0x802C72B4 => {
                cyc += 4;
                n.r[8] = ((n.r[5] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C72D0; return;
                } else {
                    cur_pc = 0x802C72C4;
                }
            }
            0x802C72C4 => {
                cyc += 4;
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C49), n.r[3] as u8);
                n.cycles = cyc; n.pc = 0x802C72D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c72d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C72D0 => {
                cyc += 30;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x10));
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
                cur_pc = 0x802C7344;
            }
            0x802C7344 => {
                cyc += 4;
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C7354 => {
                cyc += 2;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x9F)) as u64;
                cur_pc = 0x802C7358;
            }
            0x802C7358 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[2] != n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7400; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7368; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7368(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7368 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x3F000000u64;
                if b_taken {
                    cur_pc = 0x802C738C;
                } else {
                    cur_pc = 0x802C7378;
                }
            }
            0x802C7378 => {
                cyc += 6;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.fpu_swc1(0, (n.r[1] as u32).wrapping_add(0x7C28));
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.fpu_swc1(0, (n.r[1] as u32).wrapping_add(0x7C2C));
                cur_pc = 0x802C738C;
            }
            0x802C738C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C7398u64;
                n.r[4] = 0x9u64;
                n.cycles = cyc; n.pc = 0x80258500; return;
            }
            0x802C7398 => {
                cyc += 7;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x9C4)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7400; return;
                } else {
                    cur_pc = 0x802C73B4;
                }
            }
            0x802C73B4 => {
                cyc += 20;
                n.w32((n.r[28] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x38), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x3C), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.w32((n.r[28] as u32).wrapping_add(0x40), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x44), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x48), n.r[3] as u32);
                n.r[3] = 0x1Eu64;
                n.w32((n.r[28] as u32).wrapping_add(0x28), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.w32((n.r[28] as u32).wrapping_add(0x30), n.r[3] as u32);
                n.r[3] = 0x1u64;
                n.r[2] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0x96), n.r[3] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x97), n.r[3] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0x98), n.r[3] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[2] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3E), n.r[3] as u8);
                n.cycles = cyc; n.pc = 0x802C7400; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7400(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7400 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C7410 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_add(0x7C10)) as i32 as i64 as u64;
                cur_pc = 0x802C7420;
            }
            0x802C7420 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[3] as i64) { 1 } else { 0 };
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[1] != 0u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7C14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C74F0; return;
                } else {
                    cur_pc = 0x802C7438;
                }
            }
            0x802C7438 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7514; return;
                } else {
                    cur_pc = 0x802C7444;
                }
            }
            0x802C7444 => {
                cyc += 10;
                n.r[5] = ((n.r[2] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFFFFFFF6A0u64;
                n.mult(n.r[5] as i32, n.r[7] as i32);
                n.r[6] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[7] = n.lo;
                n.div(n.r[7] as i32, n.r[6] as i32);
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    cur_pc = 0x802C7470;
                } else {
                    cur_pc = 0x802C746C;
                }
            }
            0x802C746C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C746C); return;
            }
            0x802C7470 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[6] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7488; return;
                } else {
                    cur_pc = 0x802C747C;
                }
            }
            0x802C747C => {
                cyc += 2;
                let b_taken = n.r[7] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7488; return;
                } else {
                    cur_pc = 0x802C7484;
                }
            }
            0x802C7484 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C7484); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7488(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7488 => {
                cyc += 13;
                n.r[7] = n.lo;
                n.r[7] = n.lo;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xD48)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x444C), n.r[7] as u16);
                n.r[7] = 0x960u64;
                n.mult(n.r[5] as i32, n.r[7] as i32);
                n.r[7] = n.lo;
                n.div(n.r[7] as i32, n.r[6] as i32);
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    cur_pc = 0x802C74C0;
                } else {
                    cur_pc = 0x802C74BC;
                }
            }
            0x802C74BC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C74BC); return;
            }
            0x802C74C0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[6] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x802C74D8;
                } else {
                    cur_pc = 0x802C74CC;
                }
            }
            0x802C74CC => {
                cyc += 2;
                let b_taken = n.r[7] != n.r[1];
                if b_taken {
                    cur_pc = 0x802C74D8;
                } else {
                    cur_pc = 0x802C74D4;
                }
            }
            0x802C74D4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C74D4); return;
            }
            0x802C74D8 => {
                cyc += 6;
                n.r[7] = n.lo;
                n.r[7] = n.lo;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x258)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4450), n.r[7] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7534; return;
                } else {
                    cur_pc = 0x802C74F0;
                }
            }
            0x802C74F0 => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xD48u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x258u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7534; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7514; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7514(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7514 => {
                cyc += 9;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0x3E8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0xBB8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                cur_pc = 0x802C7534;
            }
            0x802C7534 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C7544 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C43)) as u64;
                cur_pc = 0x802C754C;
            }
            0x802C754C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C75B0; return;
                } else {
                    cur_pc = 0x802C755C;
                }
            }
            0x802C755C => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C75B0; return;
                } else {
                    cur_pc = 0x802C756C;
                }
            }
            0x802C756C => {
                cyc += 4;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = n.r8((n.r[23] as u32).wrapping_add(0x7C3E)) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C75B0; return;
                } else {
                    cur_pc = 0x802C757C;
                }
            }
            0x802C757C => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C7588u64;
                n.r[4] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802584BC; return;
            }
            0x802C7588 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[2] as u32);
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802C7598u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            0x802C7598 => {
                cyc += 5;
                n.r[5] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C75ACu64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x80288284; return;
            }
            0x802C75AC => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C75B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c75b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C75B0 => {
                cyc += 4;
                n.r[23] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[23] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C75D0;
                } else {
                    cur_pc = 0x802C75C0;
                }
            }
            0x802C75C0 => {
                cyc += 4;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = n.r8((n.r[23] as u32).wrapping_add(0x7C3E)) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802C75F8;
                } else {
                    cur_pc = 0x802C75D0;
                }
            }
            0x802C75D0 => {
                cyc += 6;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = n.r8((n.r[23] as u32).wrapping_add(0x7C3B)) as i8 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[23] as i64) < (51i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802C75EC;
                } else {
                    cur_pc = 0x802C75E8;
                }
            }
            0x802C75E8 => {
                cyc += 2;
                n.r[23] = 0x32u64;
                cur_pc = 0x802C75EC;
            }
            0x802C75EC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3B), n.r[23] as u8);
                if b_taken {
                    cur_pc = 0x802C7618;
                } else {
                    cur_pc = 0x802C75F8;
                }
            }
            0x802C75F8 => {
                cyc += 5;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = n.r8((n.r[23] as u32).wrapping_add(0x7C3B)) as i8 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[23] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802C7610;
                } else {
                    cur_pc = 0x802C760C;
                }
            }
            0x802C760C => {
                cyc += 2;
                n.r[23] = 0x0u64;
                cur_pc = 0x802C7610;
            }
            0x802C7610 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3B), n.r[23] as u8);
                cur_pc = 0x802C7618;
            }
            0x802C7618 => {
                cyc += 10;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = n.r8((n.r[23] as u32).wrapping_add(0x7C3B)) as i8 as i64 as u64;
                n.r[22] = 0x4u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.divu(n.r[23] as u32, n.r[22] as u32);
                n.r[23] = n.lo;
                n.r[23] = n.lo;
                n.r[3] = n.r[23];
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7644; return;
                } else {
                    cur_pc = 0x802C7640;
                }
            }
            0x802C7640 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C7640); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7644(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7644 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C7650u64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802C7650 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x7C3A)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802C7670;
                } else {
                    cur_pc = 0x802C7664;
                }
            }
            0x802C7664 => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C76FC; return;
                } else {
                    cur_pc = 0x802C7670;
                }
            }
            0x802C7670 => {
                cyc += 4;
                n.r[23] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x5u64;
                let b_taken = n.r[23] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C769C;
                } else {
                    cur_pc = 0x802C7680;
                }
            }
            0x802C7680 => {
                cyc += 4;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = n.r8((n.r[23] as u32).wrapping_add(0x7C3E)) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C76FC; return;
                } else {
                    cur_pc = 0x802C7690;
                }
            }
            0x802C7690 => {
                cyc += 3;
                n.r[23] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    cur_pc = 0x802C76A4;
                } else {
                    cur_pc = 0x802C769C;
                }
            }
            0x802C769C => {
                cyc += 3;
                n.r[23] = 0x4u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                cur_pc = 0x802C76A4;
            }
            0x802C76A4 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x10000u64;
                n.r[9] = n.r[9] | 0x5F90u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3804)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x9u64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C76D0u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c76d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C76D0 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x10000u64;
                n.r[9] = n.r[9] | 0x5F90u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3804)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x9u64;
                n.r[12] = 0x2u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C76FCu64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802C76FC => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C770C => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C45)) as u64;
                cur_pc = 0x802C7714;
            }
            0x802C7714 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C77A0; return;
                } else {
                    cur_pc = 0x802C7724;
                }
            }
            0x802C7724 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x7C44)) as u64;
                n.r[4] = n.r[3] & 0x1u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802C7764;
                } else {
                    cur_pc = 0x802C7738;
                }
            }
            0x802C7738 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0xC1A)) as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7790; return;
                } else {
                    cur_pc = 0x802C7748;
                }
            }
            0x802C7748 => {
                cyc += 7;
                n.r[4] = 0x4u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C45), n.r[4] as u8);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C44), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C77B4; return;
                } else {
                    cur_pc = 0x802C7764;
                }
            }
            0x802C7764 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0xC1A)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7790; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7774; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7774(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7774 => {
                cyc += 7;
                n.r[4] = 0x4u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C45), n.r[4] as u8);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C44), n.r[3] as u8);
                if b_taken {
                    cur_pc = 0x802C77B4;
                } else {
                    cur_pc = 0x802C7790;
                }
            }
            0x802C7790 => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C45), n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x802C77B4;
                } else {
                    cur_pc = 0x802C77A0;
                }
            }
            0x802C77A0 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C44), 0u64 as u8);
                n.r[2] = 0x4u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C45), n.r[2] as u8);
                cur_pc = 0x802C77B4;
            }
            0x802C77B4 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C47)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7840; return;
                } else {
                    cur_pc = 0x802C77C4;
                }
            }
            0x802C77C4 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x7C46)) as u64;
                n.r[4] = n.r[3] & 0x1u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802C7804;
                } else {
                    cur_pc = 0x802C77D8;
                }
            }
            0x802C77D8 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0xC1B)) as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7830; return;
                } else {
                    cur_pc = 0x802C77E8;
                }
            }
            0x802C77E8 => {
                cyc += 7;
                n.r[4] = 0x4u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C47), n.r[4] as u8);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C46), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7854; return;
                } else {
                    cur_pc = 0x802C7804;
                }
            }
            0x802C7804 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0xC1B)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7830; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7814; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7814(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7814 => {
                cyc += 7;
                n.r[4] = 0x4u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C47), n.r[4] as u8);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C46), n.r[3] as u8);
                if b_taken {
                    cur_pc = 0x802C7854;
                } else {
                    cur_pc = 0x802C7830;
                }
            }
            0x802C7830 => {
                cyc += 4;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C47), n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x802C7854;
                } else {
                    cur_pc = 0x802C7840;
                }
            }
            0x802C7840 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C46), 0u64 as u8);
                n.r[2] = 0x4u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C47), n.r[2] as u8);
                cur_pc = 0x802C7854;
            }
            0x802C7854 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C7864 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x7C2C)) as i32 as i64 as u64;
                n.fpu_lwc1(0, n.r[21] as u32);
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC35)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802C78A4;
                } else {
                    cur_pc = 0x802C7888;
                }
            }
            0x802C7888 => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = n.r16((n.r[21] as u32).wrapping_add(0x7C34)) as i16 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (4000i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[21] as i64) < (-3999i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802C78A4;
                } else {
                    cur_pc = 0x802C789C;
                }
            }
            0x802C789C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7910; return;
                } else {
                    cur_pc = 0x802C78A4;
                }
            }
            0x802C78A4 => {
                cyc += 6;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC2C)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (31i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[21] as i64) < (-30i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C78E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C78BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c78bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C78BC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802C7910;
                } else {
                    cur_pc = 0x802C78C4;
                }
            }
            0x802C78C4 => {
                cyc += 4;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26AC));
                n.r[18] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802C78D4u64;
                n.fpu_s(1, 0, 0, 2);
                n.cycles = cyc; n.pc = 0x802C7C1C; return;
            }
            0x802C78D4 => {
                cyc += 3;
                n.fpu_s(60, 0, 0, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C795C; return;
                } else {
                    cur_pc = 0x802C78E0;
                }
            }
            0x802C78E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C795C; return;
                } else {
                    cur_pc = 0x802C78E8;
                }
            }
            0x802C78E8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26A8));
                n.r[18] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C78FCu64;
                n.fpu_s(0, 0, 0, 2);
                n.cycles = cyc; n.pc = 0x802C7C1C; return;
            }
            0x802C78FC => {
                cyc += 3;
                n.fpu_s(62, 0, 0, 2);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C795C; return;
                } else {
                    cur_pc = 0x802C7908;
                }
            }
            0x802C7908 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C795C; return;
                } else {
                    cur_pc = 0x802C7910;
                }
            }
            0x802C7910 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26A4));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7948; return;
                } else {
                    cur_pc = 0x802C7930;
                }
            }
            0x802C7930 => {
                cyc += 4;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_s(62, 0, 0, 4);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C795C; return;
                } else {
                    cur_pc = 0x802C7940;
                }
            }
            0x802C7940 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 4, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C795C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7948; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7948(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7948 => {
                cyc += 4;
                n.fpu_s(1, 0, 0, 2);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802C795C;
                } else {
                    cur_pc = 0x802C7958;
                }
            }
            0x802C7958 => {
                cyc += 2;
                n.fpu_s(6, 0, 4, 0);
                cur_pc = 0x802C795C;
            }
            0x802C795C => {
                cyc += 18;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x7C2C)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[21] as u32);
                n.fpu_s(1, 0, 2, 0);
                n.r[1] = 0x42C80000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x3F000000u64;
                n.fpu_s(6, 4, 0, 0);
                n.fpu_s(2, 4, 4, 6);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(62, 0, 0, 2);
                n.fpu_s(36, 4, 4, 0);
                n.r[10] = n.fpu_mfc1(4);
                let b_taken = n.fpu_cond();
                n.r[1] = 0x3F000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C79D8; return;
                } else {
                    cur_pc = 0x802C79A4;
                }
            }
            0x802C79A4 => {
                cyc += 11;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[1] = 0x40000000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.fpu_s(1, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x4u64;
                n.fpu_s(2, 0, 0, 2);
                n.r[3] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802C79D0u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C79D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C79FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C79D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c79d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C79D8 => {
                cyc += 9;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.fpu_s(2, 0, 0, 2);
                n.r[2] = 0x4u64;
                n.r[3] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C79FCu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C79FC => {
                cyc += 9;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x7C28)) as i32 as i64 as u64;
                n.r[1] = 0x3F000000u64;
                n.fpu_lwc1(0, n.r[21] as u32);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(62, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802C7A40;
                } else {
                    cur_pc = 0x802C7A20;
                }
            }
            0x802C7A20 => {
                cyc += 8;
                n.fpu_s(1, 6, 4, 0);
                n.r[1] = 0x40000000u64;
                n.fpu_s(1, 6, 4, 6);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(2, 6, 6, 4);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C7A5C;
                } else {
                    cur_pc = 0x802C7A40;
                }
            }
            0x802C7A40 => {
                cyc += 8;
                n.fpu_s(1, 6, 0, 4);
                n.r[1] = 0x40000000u64;
                n.fpu_s(1, 6, 4, 6);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(2, 6, 6, 4);
                cur_pc = 0x802C7A5C;
            }
            0x802C7A5C => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x26A0));
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC2D)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as i8 as i64 as u64;
                n.fpu_s(2, 2, 2, 6);
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7AEC; return;
                } else {
                    cur_pc = 0x802C7A7C;
                }
            }
            0x802C7A7C => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7AB0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7A84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7a84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7A84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C7A8Cu64;
                n.cycles = cyc; n.pc = 0x802C7BC0; return;
            }
            0x802C7A8C => {
                cyc += 3;
                n.fpu_s(60, 0, 0, 4);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802C7AEC;
                } else {
                    cur_pc = 0x802C7A98;
                }
            }
            0x802C7A98 => {
                cyc += 4;
                n.fpu_s(1, 0, 0, 2);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7B38; return;
                } else {
                    cur_pc = 0x802C7AA8;
                }
            }
            0x802C7AA8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 4, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7B38; return;
                } else {
                    cur_pc = 0x802C7AB0;
                }
            }
            0x802C7AB0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C7AB8u64;
                n.cycles = cyc; n.pc = 0x802C7BC0; return;
            }
            0x802C7AB8 => {
                cyc += 7;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_s(1, 6, 6, 4);
                n.fpu_s(62, 0, 0, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802C7AEC;
                } else {
                    cur_pc = 0x802C7AD4;
                }
            }
            0x802C7AD4 => {
                cyc += 4;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_s(62, 0, 0, 6);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7B38; return;
                } else {
                    cur_pc = 0x802C7AE4;
                }
            }
            0x802C7AE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 6, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7B38; return;
                } else {
                    cur_pc = 0x802C7AEC;
                }
            }
            0x802C7AEC => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x269C));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7B24; return;
                } else {
                    cur_pc = 0x802C7B0C;
                }
            }
            0x802C7B0C => {
                cyc += 4;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_s(62, 0, 0, 4);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7B38; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7B1C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7b1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7B1C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 4, 0);
                if b_taken {
                    cur_pc = 0x802C7B38;
                } else {
                    cur_pc = 0x802C7B24;
                }
            }
            0x802C7B24 => {
                cyc += 4;
                n.fpu_s(1, 0, 0, 2);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802C7B38;
                } else {
                    cur_pc = 0x802C7B34;
                }
            }
            0x802C7B34 => {
                cyc += 2;
                n.fpu_s(6, 0, 4, 0);
                cur_pc = 0x802C7B38;
            }
            0x802C7B38 => {
                cyc += 8;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x7C28)) as i32 as i64 as u64;
                n.fpu_s(62, 0, 0, 2);
                n.fpu_swc1(0, n.r[21] as u32);
                let b_taken = n.fpu_cond();
                n.r[1] = 0x3F000000u64;
                if b_taken {
                    cur_pc = 0x802C7B8C;
                } else {
                    cur_pc = 0x802C7B58;
                }
            }
            0x802C7B58 => {
                cyc += 11;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[1] = 0x40000000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.fpu_s(1, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.fpu_s(2, 0, 0, 2);
                n.r[3] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802C7B84u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C7B84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C7BB0;
                } else {
                    cur_pc = 0x802C7B8C;
                }
            }
            0x802C7B8C => {
                cyc += 9;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7850)) as i32 as i64 as u64;
                n.fpu_s(2, 0, 0, 2);
                n.r[2] = 0x3u64;
                n.r[3] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802C7BB0u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802C7BB0 => {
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

pub fn f_802c7bc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7BC0 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC2D)) as i8 as i64 as u64;
                n.r[1] = 0x42A00000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x3F800000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = (n.r[2] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802C7BEC;
                } else {
                    cur_pc = 0x802C7BE8;
                }
            }
            0x802C7BE8 => {
                cyc += 2;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C7BEC;
            }
            0x802C7BEC => {
                cyc += 12;
                n.fpu_mtc1(4, n.r[2] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.fpu_w(32, 4, 4);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 4, 6);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0x40000000u64;
                n.fpu_s(1, 4, 6, 4);
                n.fpu_mtc1(6, n.r[1] as u32);
                let j_tgt = n.r[31] as u32;
                n.fpu_s(3, 4, 4, 6);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C7C1C => {
                cyc += 3;
                n.r[19] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = 0x3F000000u64;
                cur_pc = 0x802C7C24;
            }
            0x802C7C24 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = (n.r[19] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7C38; return;
                } else {
                    cur_pc = 0x802C7C34;
                }
            }
            0x802C7C34 => {
                cyc += 2;
                n.r[19] = (0u32.wrapping_sub(n.r[19] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C7C38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7c38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7C38 => {
                cyc += 11;
                n.fpu_mtc1(2, n.r[19] as u32);
                n.r[19] = 0x10Eu64;
                n.fpu_mtc1(4, n.r[19] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_w(32, 4, 4);
                n.fpu_s(3, 2, 2, 4);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(2, 2, 2, 4);
                let b_taken = n.r[18] == 0u64;
                if b_taken {
                    cur_pc = 0x802C7C6C;
                } else {
                    cur_pc = 0x802C7C64;
                }
            }
            0x802C7C64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(0, 2, 2, 4);
                if b_taken {
                    cur_pc = 0x802C7C70;
                } else {
                    cur_pc = 0x802C7C6C;
                }
            }
            0x802C7C6C => {
                cyc += 2;
                n.fpu_s(1, 2, 4, 2);
                cur_pc = 0x802C7C70;
            }
            0x802C7C70 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x2698));
                n.fpu_s(62, 0, 2, 4);
                let b_taken = n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802C7C88;
                } else {
                    cur_pc = 0x802C7C84;
                }
            }
            0x802C7C84 => {
                cyc += 2;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2694));
                cur_pc = 0x802C7C88;
            }
            0x802C7C88 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x2690));
                n.fpu_s(60, 0, 2, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802C7CA0;
                } else {
                    cur_pc = 0x802C7C9C;
                }
            }
            0x802C7C9C => {
                cyc += 2;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x268C));
                cur_pc = 0x802C7CA0;
            }
            0x802C7CA0 => {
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

pub fn f_802c7cb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7CB0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C7CF4;
                } else {
                    cur_pc = 0x802C7CE0;
                }
            }
            0x802C7CE0 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C7D04;
                } else {
                    cur_pc = 0x802C7CF4;
                }
            }
            0x802C7CF4 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C7D04;
            }
            0x802C7D04 => {
                cyc += 17;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16(n.r[23] as u32, 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x4), 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802C7D48u64;
                n.r[23] = 0x4268u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802C7D48 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7D6C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7D5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7d5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7D5C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x7C08)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C7D78;
                } else {
                    cur_pc = 0x802C7D6C;
                }
            }
            0x802C7D6C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802C7D78;
            }
            0x802C7D78 => {
                cyc += 13;
                n.r[11] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7BFC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C00)) as i32 as i64 as u64;
                n.r[1] = 0x5u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[1];
                n.r[8] = 0x9u64;
                if b_taken {
                    cur_pc = 0x802C7DCC;
                } else {
                    cur_pc = 0x802C7DAC;
                }
            }
            0x802C7DAC => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C7DCCu64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802C7DCC => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7C04)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C7DECu64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802C7DEC => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C7DFC => {
                cyc += 2;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.cycles = cyc; n.pc = 0x802C7E00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7e00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7E00 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7E94; return;
                } else {
                    cur_pc = 0x802C7E10;
                }
            }
            0x802C7E10 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x802C7E3C;
                } else {
                    cur_pc = 0x802C7E18;
                }
            }
            0x802C7E18 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x802C7E3C;
                } else {
                    cur_pc = 0x802C7E20;
                }
            }
            0x802C7E20 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x802C7E3C;
                } else {
                    cur_pc = 0x802C7E28;
                }
            }
            0x802C7E28 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    cur_pc = 0x802C7E3C;
                } else {
                    cur_pc = 0x802C7E30;
                }
            }
            0x802C7E30 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7E94; return;
                } else {
                    cur_pc = 0x802C7E38;
                }
            }
            0x802C7E38 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802C7E38); return;
            }
            0x802C7E3C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0xC2C)) as i8 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (51i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[2] as i64) < (-50i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802C7E58;
                } else {
                    cur_pc = 0x802C7E50;
                }
            }
            0x802C7E50 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7E84; return;
                } else {
                    cur_pc = 0x802C7E58;
                }
            }
            0x802C7E58 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7C3C)) as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (101i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7E74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7E70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7e70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7E70 => {
                cyc += 2;
                n.r[2] = 0x64u64;
                cur_pc = 0x802C7E74;
            }
            0x802C7E74 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3C), n.r[2] as u8);
                let b_taken = 0u64 == 0u64;
                n.r[19] = n.r[2];
                if b_taken {
                    cur_pc = 0x802C7EBC;
                } else {
                    cur_pc = 0x802C7E84;
                }
            }
            0x802C7E84 => {
                cyc += 4;
                n.r[19] = 0x14u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C3C), n.r[19] as u8);
                if b_taken {
                    cur_pc = 0x802C7EBC;
                } else {
                    cur_pc = 0x802C7E94;
                }
            }
            0x802C7E94 => {
                cyc += 11;
                n.r[14] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = 0x3FC00000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_mtc1(0, n.r[14] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[19] = n.fpu_mfc1(0);
                cur_pc = 0x802C7EBC;
            }
            0x802C7EBC => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C7ECC => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF0)) as i32 as i64 as u64;
                n.fpu_lwc1(0, n.r[2] as u32);
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    cur_pc = 0x802C7EFC;
                } else {
                    cur_pc = 0x802C7EF0;
                }
            }
            0x802C7EF0 => {
                cyc += 3;
                n.fpu_mtc1(2, n.r[1] as u32);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7F08; return;
                } else {
                    cur_pc = 0x802C7EFC;
                }
            }
            0x802C7EFC => {
                cyc += 4;
                n.r[1] = 0x40800000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.cycles = cyc; n.pc = 0x802C7F08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7f08(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7F08 => {
                cyc += 8;
                n.fpu_s(2, 0, 0, 2);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF4)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[2] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C7F28 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[3] = 0xFFu64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C7FE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7F58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7f58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7F58 => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF38u64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802C7FD8;
            }
            0x802C7FD8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7C48), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C8064; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C7FE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c7fe0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C7FE0 => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF9Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x96u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0x96u64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0x96u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0x96u64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[9] = 0xCu64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.cycles = cyc; n.pc = 0x802C8060; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

