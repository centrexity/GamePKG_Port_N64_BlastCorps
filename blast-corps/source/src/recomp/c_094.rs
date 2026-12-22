// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802A2FA4 {
            if v_pc < 0x802A27C0 {
                if v_pc < 0x802A23E0 {
                    if v_pc < 0x802A21C4 {
                        if v_pc >= 0x802A2004 && v_pc <= 0x802A2070 { f_802a2004(n); }
                        else                         if v_pc >= 0x802A207C && v_pc <= 0x802A210C { f_802a207c(n); }
                        else                         if v_pc >= 0x802A2120 && v_pc <= 0x802A21AC { f_802a2120(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A21C4 && v_pc <= 0x802A2258 { f_802a21c4(n); }
                        else                         if v_pc >= 0x802A2260 && v_pc <= 0x802A22C8 { f_802a2260(n); }
                        else                         if v_pc >= 0x802A22D8 && v_pc <= 0x802A2358 { f_802a22d8(n); }
                        else                         if v_pc >= 0x802A2360 && v_pc <= 0x802A23C0 { f_802a2360(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A2564 {
                        if v_pc >= 0x802A23E0 && v_pc <= 0x802A2438 { f_802a23e0(n); }
                        else                         if v_pc >= 0x802A2458 && v_pc <= 0x802A2458 { f_802a2458(n); }
                        else                         if v_pc >= 0x802A24BC && v_pc <= 0x802A255C { f_802a24bc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A2564 && v_pc <= 0x802A2600 { f_802a2564(n); }
                        else                         if v_pc >= 0x802A2608 && v_pc <= 0x802A2684 { f_802a2608(n); }
                        else                         if v_pc >= 0x802A26A8 && v_pc <= 0x802A2730 { f_802a26a8(n); }
                        else                         if v_pc >= 0x802A2738 && v_pc <= 0x802A27B8 { f_802a2738(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802A2BF4 {
                    if v_pc < 0x802A297C {
                        if v_pc >= 0x802A27C0 && v_pc <= 0x802A284C { f_802a27c0(n); }
                        else                         if v_pc >= 0x802A2854 && v_pc <= 0x802A2854 { f_802a2854(n); }
                        else                         if v_pc >= 0x802A28D4 && v_pc <= 0x802A2954 { f_802a28d4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A297C && v_pc <= 0x802A29EC { f_802a297c(n); }
                        else                         if v_pc >= 0x802A29F4 && v_pc <= 0x802A2A80 { f_802a29f4(n); }
                        else                         if v_pc >= 0x802A2A98 && v_pc <= 0x802A2B30 { f_802a2a98(n); }
                        else                         if v_pc >= 0x802A2B44 && v_pc <= 0x802A2BB0 { f_802a2b44(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A2DE8 {
                        if v_pc >= 0x802A2BF4 && v_pc <= 0x802A2C88 { f_802a2bf4(n); }
                        else                         if v_pc >= 0x802A2C90 && v_pc <= 0x802A2D10 { f_802a2c90(n); }
                        else                         if v_pc >= 0x802A2D28 && v_pc <= 0x802A2D4C { f_802a2d28(n); }
                        else                         if v_pc >= 0x802A2D68 && v_pc <= 0x802A2D68 { f_802a2d68(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A2DE8 && v_pc <= 0x802A2DE8 { f_802a2de8(n); }
                        else                         if v_pc >= 0x802A2E68 && v_pc <= 0x802A2EE0 { f_802a2e68(n); }
                        else                         if v_pc >= 0x802A2EEC && v_pc <= 0x802A2F14 { f_802a2eec(n); }
                        else                         if v_pc >= 0x802A2F24 && v_pc <= 0x802A2F24 { f_802a2f24(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802A37CC {
                if v_pc < 0x802A33DC {
                    if v_pc < 0x802A3178 {
                        if v_pc >= 0x802A2FA4 && v_pc <= 0x802A3028 { f_802a2fa4(n); }
                        else                         if v_pc >= 0x802A303C && v_pc <= 0x802A30C8 { f_802a303c(n); }
                        else                         if v_pc >= 0x802A30DC && v_pc <= 0x802A3170 { f_802a30dc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A3178 && v_pc <= 0x802A31BC { f_802a3178(n); }
                        else                         if v_pc >= 0x802A3210 && v_pc <= 0x802A32A4 { f_802a3210(n); }
                        else                         if v_pc >= 0x802A32B4 && v_pc <= 0x802A3338 { f_802a32b4(n); }
                        else                         if v_pc >= 0x802A3340 && v_pc <= 0x802A33C4 { f_802a3340(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A3658 {
                        if v_pc >= 0x802A33DC && v_pc <= 0x802A346C { f_802a33dc(n); }
                        else                         if v_pc >= 0x802A3480 && v_pc <= 0x802A350C { f_802a3480(n); }
                        else                         if v_pc >= 0x802A351C && v_pc <= 0x802A35AC { f_802a351c(n); }
                        else                         if v_pc >= 0x802A35B4 && v_pc <= 0x802A3650 { f_802a35b4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A3658 && v_pc <= 0x802A36AC { f_802a3658(n); }
                        else                         if v_pc >= 0x802A36B8 && v_pc <= 0x802A370C { f_802a36b8(n); }
                        else                         if v_pc >= 0x802A3714 && v_pc <= 0x802A3768 { f_802a3714(n); }
                        else                         if v_pc >= 0x802A3770 && v_pc <= 0x802A37C4 { f_802a3770(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802A3B94 {
                    if v_pc < 0x802A396C {
                        if v_pc >= 0x802A37CC && v_pc <= 0x802A3824 { f_802a37cc(n); }
                        else                         if v_pc >= 0x802A385C && v_pc <= 0x802A38DC { f_802a385c(n); }
                        else                         if v_pc >= 0x802A38F4 && v_pc <= 0x802A3940 { f_802a38f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A396C && v_pc <= 0x802A39E8 { f_802a396c(n); }
                        else                         if v_pc >= 0x802A39F0 && v_pc <= 0x802A3A38 { f_802a39f0(n); }
                        else                         if v_pc >= 0x802A3A40 && v_pc <= 0x802A3AD4 { f_802a3a40(n); }
                        else                         if v_pc >= 0x802A3AEC && v_pc <= 0x802A3B7C { f_802a3aec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802A3DF8 {
                        if v_pc >= 0x802A3B94 && v_pc <= 0x802A3C24 { f_802a3b94(n); }
                        else                         if v_pc >= 0x802A3C3C && v_pc <= 0x802A3CD4 { f_802a3c3c(n); }
                        else                         if v_pc >= 0x802A3CDC && v_pc <= 0x802A3D18 { f_802a3cdc(n); }
                        else                         if v_pc >= 0x802A3D54 && v_pc <= 0x802A3DDC { f_802a3d54(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802A3DF8 && v_pc <= 0x802A3E80 { f_802a3df8(n); }
                        else                         if v_pc >= 0x802A3E9C && v_pc <= 0x802A3F28 { f_802a3e9c(n); }
                        else                         if v_pc >= 0x802A3F30 && v_pc <= 0x802A3FB8 { f_802a3f30(n); }
                        else                         if v_pc >= 0x802A3FDC && v_pc <= 0x802A3FDC { f_802a3fdc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802A2004 || nxt > 0x802A3FDC { return; }
    }
}

pub fn f_802a2004(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2004 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3A00)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A2010;
                }
            }
            0x802A2010 => {
                cyc += 3;
                n.r[1] = 0x11u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A2028;
                } else {
                    cur_pc = 0x802A201C;
                }
            }
            0x802A201C => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3A4C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A2028;
                }
            }
            0x802A2028 => {
                cyc += 3;
                n.r[1] = 0x12u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A2040;
                } else {
                    cur_pc = 0x802A2034;
                }
            }
            0x802A2034 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3BA0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A2040;
                }
            }
            0x802A2040 => {
                cyc += 3;
                n.r[1] = 0x1Au64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A2058;
                } else {
                    cur_pc = 0x802A204C;
                }
            }
            0x802A204C => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3BD4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A2058;
                }
            }
            0x802A2058 => {
                cyc += 3;
                n.r[1] = 0x1Du64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A2070;
                } else {
                    cur_pc = 0x802A2064;
                }
            }
            0x802A2064 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3CE0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A20CC; return;
                } else {
                    cur_pc = 0x802A2070;
                }
            }
            0x802A2070 => {
                cyc += 3;
                n.r[1] = 0x21u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A2088; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A207C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a207c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A207C => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3DD4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A20CC;
                } else {
                    cur_pc = 0x802A2088;
                }
            }
            0x802A2088 => {
                cyc += 3;
                n.r[1] = 0x39u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A20A0;
                } else {
                    cur_pc = 0x802A2094;
                }
            }
            0x802A2094 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3EB0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A20CC;
                } else {
                    cur_pc = 0x802A20A0;
                }
            }
            0x802A20A0 => {
                cyc += 3;
                n.r[1] = 0x3Au64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A20B8;
                } else {
                    cur_pc = 0x802A20AC;
                }
            }
            0x802A20AC => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF802D0000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x3F74)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A20CC;
                } else {
                    cur_pc = 0x802A20B8;
                }
            }
            0x802A20B8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x18FC), 0u32);
                n.r[1] = 0xFFFFFFFF803C0000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x18F8), 0u32);
                if b_taken {
                    cur_pc = 0x802A20E0;
                } else {
                    cur_pc = 0x802A20CC;
                }
            }
            0x802A20CC => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x18F8), n.r[10] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x18FC), n.r[10] as u32);
                cur_pc = 0x802A20E0;
            }
            0x802A20E0 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A20F4 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                let b_taken = n.r[16] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A214C; return;
                } else {
                    cur_pc = 0x802A210C;
                }
            }
            0x802A210C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = n.r64((n.r[2] as u32).wrapping_add(0x4A98));
                n.r[1] = 0x800u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A214C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A2120; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2120(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2120 => {
                cyc += 5;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = ((n.r[12] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = 0xFFu64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A2130;
            }
            0x802A2130 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    cur_pc = 0x802A214C;
                } else {
                    cur_pc = 0x802A2138;
                }
            }
            0x802A2138 => {
                cyc += 5;
                n.w8((n.r[2] as u32).wrapping_add(0xC), n.r[4] as u8);
                n.w8((n.r[2] as u32).wrapping_add(0xD), 0u64 as u8);
                n.w8((n.r[2] as u32).wrapping_add(0xE), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2130; return; }
                    cur_pc = 0x802A2130;
                } else {
                    cur_pc = 0x802A214C;
                }
            }
            0x802A214C => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A2164 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF802F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x31u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] != n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                if b_taken {
                    cur_pc = 0x802A2198;
                } else {
                    cur_pc = 0x802A2184;
                }
            }
            0x802A2184 => {
                cyc += 3;
                n.r[1] = 0x24u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A2198;
                } else {
                    cur_pc = 0x802A2190;
                }
            }
            0x802A2190 => {
                cyc += 3;
                n.r[3] = 0x2u64;
                n.w8((n.r[16] as u32).wrapping_add(0x4), n.r[3] as u8);
                cur_pc = 0x802A2198;
            }
            0x802A2198 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A21AC => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[31] = 0xFFFFFFFF802A21C4u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.cycles = cyc; n.pc = 0x802A2608; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a21c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A21C4 => {
                cyc += 3;
                n.r[1] = 0x38u64;
                let b_taken = n.r[11] != n.r[1];
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    cur_pc = 0x802A21E4;
                } else {
                    cur_pc = 0x802A21D0;
                }
            }
            0x802A21D0 => {
                cyc += 6;
                n.w16((n.r[1] as u32).wrapping_add(0x767C), n.r[13] as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x767E), n.r[14] as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7680), n.r[15] as u16);
                cur_pc = 0x802A21E4;
            }
            0x802A21E4 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[3] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A21FCu64;
                n.w32(n.r[2] as u32, n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802A2458; return;
            }
            0x802A21FC => {
                cyc += 24;
                n.w32((n.r[3] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x40), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x30), n.r[11] as u32);
                n.w8((n.r[3] as u32).wrapping_add(0xEB), n.r[16] as u8);
                n.w8((n.r[3] as u32).wrapping_add(0xEA), 0u64 as u8);
                n.w32(n.r[3] as u32, n.r[12] as u32);
                n.r[4] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[5] = ((n.r[3] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0xC), n.r[4] as u32);
                n.r[4] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x10), n.r[4] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x1C), n.r[4] as u32);
                n.r[4] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x14), n.r[4] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[4] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x24), n.r[4] as u32);
                n.r[4] = n.r16(n.r[12] as u32) as u64;
                n.w8((n.r[3] as u32).wrapping_add(0xE9), n.r[4] as u8);
                cur_pc = 0x802A2258;
            }
            0x802A2258 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A2270; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A2260; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2260(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2260 => {
                cyc += 4;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8(n.r[5] as u32, 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A2258; return;
                } else {
                    cur_pc = 0x802A2270;
                }
            }
            0x802A2270 => {
                cyc += 3;
                n.r[4] = n.r16(n.r[12] as u32) as u64;
                n.r[5] = ((n.r[3] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                cur_pc = 0x802A2278;
            }
            0x802A2278 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802A2290;
                } else {
                    cur_pc = 0x802A2280;
                }
            }
            0x802A2280 => {
                cyc += 4;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w16(n.r[5] as u32, 0u64 as u16);
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2278; return; }
                    cur_pc = 0x802A2278;
                } else {
                    cur_pc = 0x802A2290;
                }
            }
            0x802A2290 => {
                cyc += 3;
                n.r[4] = n.r16(n.r[12] as u32) as u64;
                n.r[5] = ((n.r[3] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                cur_pc = 0x802A2298;
            }
            0x802A2298 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802A22B0;
                } else {
                    cur_pc = 0x802A22A0;
                }
            }
            0x802A22A0 => {
                cyc += 4;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w16(n.r[5] as u32, 0u64 as u16);
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2298; return; }
                    cur_pc = 0x802A2298;
                } else {
                    cur_pc = 0x802A22B0;
                }
            }
            0x802A22B0 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x18FC)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A22D8; return;
                } else {
                    cur_pc = 0x802A22C0;
                }
            }
            0x802A22C0 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A22D8; return;
                } else {
                    cur_pc = 0x802A22C8;
                }
            }
            0x802A22C8 => {
                cyc += 5;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x18FC), n.r[4] as u32);
                n.cycles = cyc; n.pc = 0x802A22D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a22d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A22D8 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE710)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) >> 5) as i32 as i64 as u64;
                n.divu(n.r[15] as u32, n.r[4] as u32);
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802A22F8;
                } else {
                    cur_pc = 0x802A22F4;
                }
            }
            0x802A22F4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A22F4); return;
            }
            0x802A22F8 => {
                cyc += 20;
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[15] = n.lo;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE714)) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.r[4] = n.r16(n.r[4] as u32) as u64;
                n.multu(n.r[15] as u32, n.r[4] as u32);
                n.r[4] = 0xFFFFFFFF803C0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE70C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) >> 5) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.divu(n.r[13] as u32, n.r[4] as u32);
                n.r[13] = n.lo;
                n.r[13] = n.lo;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802A234C;
                } else {
                    cur_pc = 0x802A2348;
                }
            }
            0x802A2348 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802A2348); return;
            }
            0x802A234C => {
                cyc += 3;
                n.w8((n.r[3] as u32).wrapping_add(0xE8), n.r[15] as u8);
                n.r[31] = 0xFFFFFFFF802A2358u64;
                n.cycles = cyc; n.pc = 0x802A24BC; return;
            }
            0x802A2358 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A2360u64;
                n.cycles = cyc; n.pc = 0x802A23E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2360(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2360 => {
                cyc += 10;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[12] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[16] = 0x1u64;
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[12] as u32);
                cur_pc = 0x802A2384;
            }
            0x802A2384 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[9];
                if b_taken {
                    cur_pc = 0x802A23C0;
                } else {
                    cur_pc = 0x802A238C;
                }
            }
            0x802A238C => {
                cyc += 3;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x17)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802A23A0;
                } else {
                    cur_pc = 0x802A2398;
                }
            }
            0x802A2398 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_add(0x51), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x802A23A4;
                } else {
                    cur_pc = 0x802A23A0;
                }
            }
            0x802A23A0 => {
                cyc += 2;
                n.w8((n.r[12] as u32).wrapping_add(0x51), n.r[16] as u8);
                cur_pc = 0x802A23A4;
            }
            0x802A23A4 => {
                cyc += 5;
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x15)) as u64;
                n.r[28] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x14)) as u64;
                n.r[31] = 0xFFFFFFFF802A23B8u64;
                n.r[17] = n.r8((n.r[13] as u32).wrapping_add(0x16)) as u64;
                n.cycles = cyc; n.pc = 0x802A41B0; return;
            }
            0x802A23B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x19)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2384; return; }
                    cur_pc = 0x802A2384;
                } else {
                    cur_pc = 0x802A23C0;
                }
            }
            0x802A23C0 => {
                cyc += 8;
                n.w32((n.r[3] as u32).wrapping_add(0x8), n.r[12] as u32);
                n.w32(n.r[8] as u32, n.r[12] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a23e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A23E0 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[8]);
                n.r[4] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x631F)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[4] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A2418;
            }
            0x802A2418 => {
                cyc += 2;
                let b_taken = n.r[5] == n.r[6];
                if b_taken {
                    cur_pc = 0x802A2438;
                } else {
                    cur_pc = 0x802A2420;
                }
            }
            0x802A2420 => {
                cyc += 6;
                n.r[7] = n.r8((n.r[5] as u32).wrapping_add(0x31)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r8(n.r[7] as u32) as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[5] as u32).wrapping_sub(0x7), n.r[7] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2418; return; }
                    cur_pc = 0x802A2418;
                } else {
                    cur_pc = 0x802A2438;
                }
            }
            0x802A2438 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2458(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2458 => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[4] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as i32) >> 1) as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x28), n.r[5] as u32);
                n.r[5] = n.r16((n.r[4] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[4] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as i32) >> 1) as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a24bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A24BC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[10]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                cur_pc = 0x802A253C;
            }
            0x802A253C => {
                cyc += 4;
                n.r[4] = n.r32((n.r[3] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xBAu64;
                let b_taken = n.r[4] == n.r[1];
                n.r[1] = 0xBBu64;
                if b_taken {
                    cur_pc = 0x802A255C;
                } else {
                    cur_pc = 0x802A254C;
                }
            }
            0x802A254C => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[1];
                n.r[1] = 0xBCu64;
                if b_taken {
                    cur_pc = 0x802A255C;
                } else {
                    cur_pc = 0x802A2554;
                }
            }
            0x802A2554 => {
                cyc += 2;
                let b_taken = n.r[4] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A2584; return;
                } else {
                    cur_pc = 0x802A255C;
                }
            }
            0x802A255C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A2564u64;
                n.r[14] = 0xF81u64;
                n.cycles = cyc; n.pc = 0x802A0CFC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2564(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2564 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5330), n.r[16] as u32);
                n.r[4] = n.r32((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[3] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[3] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A2580u64;
                n.r[16] = n.r[3];
                n.cycles = cyc; n.pc = 0x802CE6F8; return;
            }
            0x802A2580 => {
                cyc += 2;
                n.w32((n.r[16] as u32).wrapping_add(0x44), n.r[2] as u32);
                cur_pc = 0x802A2584;
            }
            0x802A2584 => {
                cyc += 32;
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
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                cur_pc = 0x802A2600;
            }
            0x802A2600 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2608(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2608 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[25]);
                n.r[9] = n.r32((n.r[12] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[12] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A2638;
            }
            0x802A2638 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    cur_pc = 0x802A2684;
                } else {
                    cur_pc = 0x802A2640;
                }
            }
            0x802A2640 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A2648u64;
                n.r[14] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CFC; return;
            }
            0x802A2648 => {
                cyc += 6;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.w32(n.r[9] as u32, n.r[16] as u32);
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[17] = 0xFFFFFFFF80000000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                cur_pc = 0x802A265C;
            }
            0x802A265C => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802A267C;
                } else {
                    cur_pc = 0x802A2664;
                }
            }
            0x802A2664 => {
                cyc += 3;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A2670u64;
                n.r[14] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A0CFC; return;
            }
            0x802A2670 => {
                cyc += 3;
                n.w32(n.r[15] as u32, n.r[16] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A265C; return; }
                    cur_pc = 0x802A265C;
                } else {
                    cur_pc = 0x802A267C;
                }
            }
            0x802A267C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[15];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2638; return; }
                    cur_pc = 0x802A2638;
                } else {
                    cur_pc = 0x802A2684;
                }
            }
            0x802A2684 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a26a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A26A8 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[2] = n.r32((n.r[12] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A26CC;
            }
            0x802A26CC => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    cur_pc = 0x802A26E8;
                } else {
                    cur_pc = 0x802A26D4;
                }
            }
            0x802A26D4 => {
                cyc += 5;
                n.r[4] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x2), n.r[4] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A26CC; return; }
                    cur_pc = 0x802A26CC;
                } else {
                    cur_pc = 0x802A26E8;
                }
            }
            0x802A26E8 => {
                cyc += 19;
                n.r[2] = n.r32((n.r[12] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16(n.r[2] as u32, n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x2), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x4), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_add(0x6), n.r[4] as u16);
                n.r[2] = n.r32((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A2730;
            }
            0x802A2730 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A27AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A2738; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2738(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2738 => {
                cyc += 29;
                n.r[4] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x14), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0x12)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x12), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0x10)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x10), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0xE)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0xE), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0xC)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0xC), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0xA)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0xA), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0x8)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x8), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0x6)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x6), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0x4)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x4), n.r[4] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A2730; return;
                } else {
                    cur_pc = 0x802A27AC;
                }
            }
            0x802A27AC => {
                cyc += 4;
                n.r[2] = n.r32((n.r[12] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[3] = 0x4u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A27B8;
            }
            0x802A27B8 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A27F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A27C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a27c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A27C0 => {
                cyc += 12;
                n.r[4] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x6), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0x4)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x4), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0x2)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x2), n.r[4] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A27B8; return;
                } else {
                    cur_pc = 0x802A27F0;
                }
            }
            0x802A27F0 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802A283C;
                } else {
                    cur_pc = 0x802A27FC;
                }
            }
            0x802A27FC => {
                cyc += 4;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[2] = ((n.r[12] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A2808;
            }
            0x802A2808 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    cur_pc = 0x802A283C;
                } else {
                    cur_pc = 0x802A2810;
                }
            }
            0x802A2810 => {
                cyc += 11;
                n.r[4] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x10), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0xE)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0xE), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0xC)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[2] as u32).wrapping_sub(0xC), n.r[4] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2808; return; }
                    cur_pc = 0x802A2808;
                } else {
                    cur_pc = 0x802A283C;
                }
            }
            0x802A283C => {
                cyc += 5;
                n.r[2] = n.r32((n.r[12] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A284C;
            }
            0x802A284C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A297C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A2854; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2854(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2854 => {
                cyc += 33;
                n.r[1] = n.r8(n.r[2] as u32) as i8 as i64 as u64;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x1)) as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x19)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = n.r[4] | n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x19), n.r[1] as u8);
                n.r[1] = n.r8((n.r[2] as u32).wrapping_sub(0x17)) as i8 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x18), n.r[4] as u8);
                n.r[4] = n.r8((n.r[2] as u32).wrapping_sub(0x16)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = n.r[4] | n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x17), n.r[1] as u8);
                n.r[1] = n.r8((n.r[2] as u32).wrapping_sub(0x15)) as i8 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x16), n.r[4] as u8);
                n.r[4] = n.r8((n.r[2] as u32).wrapping_sub(0x14)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = n.r[4] | n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x15), n.r[1] as u8);
                n.r[1] = n.r8((n.r[2] as u32).wrapping_sub(0x13)) as i8 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x14), n.r[4] as u8);
                n.r[4] = n.r8((n.r[2] as u32).wrapping_sub(0x12)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = n.r[4] | n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x13), n.r[1] as u8);
                n.cycles = cyc; n.pc = 0x802A28D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a28d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A28D4 => {
                cyc += 33;
                n.r[1] = n.r8((n.r[2] as u32).wrapping_sub(0x11)) as i8 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x12), n.r[4] as u8);
                n.r[4] = n.r8((n.r[2] as u32).wrapping_sub(0x10)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = n.r[4] | n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x11), n.r[1] as u8);
                n.r[1] = n.r8((n.r[2] as u32).wrapping_sub(0xF)) as i8 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x10), n.r[4] as u8);
                n.r[4] = n.r8((n.r[2] as u32).wrapping_sub(0xE)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = n.r[4] | n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0xF), n.r[1] as u8);
                n.r[1] = n.r8((n.r[2] as u32).wrapping_sub(0xD)) as i8 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0xE), n.r[4] as u8);
                n.r[4] = n.r8((n.r[2] as u32).wrapping_sub(0xC)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = n.r[4] | n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0xD), n.r[1] as u8);
                n.r[1] = n.r8((n.r[2] as u32).wrapping_sub(0xB)) as i8 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0xC), n.r[4] as u8);
                n.r[4] = n.r8((n.r[2] as u32).wrapping_sub(0xA)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = n.r[4] | n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0xB), n.r[1] as u8);
                cur_pc = 0x802A2954;
            }
            0x802A2954 => {
                cyc += 10;
                n.r[1] = n.r8((n.r[2] as u32).wrapping_sub(0x9)) as i8 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0xA), n.r[4] as u8);
                n.r[4] = n.r8((n.r[2] as u32).wrapping_sub(0x8)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[4] = n.r[4] | n.r[1];
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x9), n.r[1] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[2] as u32).wrapping_sub(0x8), n.r[4] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A284C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A297C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a297c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A297C => {
                cyc += 5;
                n.r[2] = n.r32((n.r[12] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A298C;
            }
            0x802A298C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    cur_pc = 0x802A29DC;
                } else {
                    cur_pc = 0x802A2994;
                }
            }
            0x802A2994 => {
                cyc += 18;
                n.r[4] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x38), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_sub(0x34)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x34), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_sub(0x30)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x30), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_sub(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x10), n.r[4] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A298C; return; }
                    cur_pc = 0x802A298C;
                } else {
                    cur_pc = 0x802A29DC;
                }
            }
            0x802A29DC => {
                cyc += 5;
                n.r[2] = n.r32((n.r[12] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A29EC;
            }
            0x802A29EC => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A2A3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A29F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a29f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A29F4 => {
                cyc += 18;
                n.r[4] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x38), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_sub(0x34)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x34), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_sub(0x30)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x30), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_sub(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x10), n.r[4] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A29EC; return;
                } else {
                    cur_pc = 0x802A2A3C;
                }
            }
            0x802A2A3C => {
                cyc += 5;
                n.r[2] = n.r32((n.r[12] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[12] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A2A4C;
            }
            0x802A2A4C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    cur_pc = 0x802A2A80;
                } else {
                    cur_pc = 0x802A2A54;
                }
            }
            0x802A2A54 => {
                cyc += 11;
                n.r[4] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x8), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0x6)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x6), n.r[4] as u16);
                n.r[4] = n.r16((n.r[2] as u32).wrapping_sub(0x4)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[2] as u32).wrapping_sub(0x4), n.r[4] as u16);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2A4C; return; }
                    cur_pc = 0x802A2A4C;
                } else {
                    cur_pc = 0x802A2A80;
                }
            }
            0x802A2A80 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2a98(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2A98 => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803C0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[17]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE6F0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[17] = 0x6F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[18] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFC4C0)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF80210000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[23] = n.r[23] | 0xED00u64;
                n.r[18] = ((n.r[8] as u32).wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = n.r[23];
                n.r[31] = 0xFFFFFFFF802A2B04u64;
                n.r[5] = n.r[18];
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            0x802A2B04 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[23] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = n.r[17];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[18] as u32);
                n.r[31] = 0xFFFFFFFF802A2B30u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x802A2B30 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802A2B44u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2b44(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2B44 => {
                cyc += 7;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80040000u64;
                n.r[4] = n.r[23];
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[6] = n.r[6] | 0xB400u64;
                n.r[31] = 0xFFFFFFFF802A2B60u64;
                n.r[7] = 0xCu64;
                n.cycles = cyc; n.pc = 0x802C4108; return;
            }
            0x802A2B60 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A2B68u64;
                n.r[7] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802C4108; return;
            }
            0x802A2B68 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A2B70u64;
                n.cycles = cyc; n.pc = 0x802A44E4; return;
            }
            0x802A2B70 => {
                cyc += 16;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[5] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A2BB0 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE6F0)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[10] = 0x800u64;
                n.r[16] = n.r[9];
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[9] as u32);
                n.r[4] = n.r[16];
                n.r[31] = 0xFFFFFFFF802A2BF4u64;
                n.r[5] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2bf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2BF4 => {
                cyc += 13;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0x6F0000u64;
                n.r[10] = 0x800u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFC4C0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF802A2C28u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x802A2C28 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802A2C3Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802A2C3C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A2C54 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[9] as u32) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4A6E)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8(n.r[12] as u32, n.r[11] as u8);
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDFD8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A2C88;
            }
            0x802A2C88 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A2D4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A2C90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2c90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2C90 => {
                cyc += 31;
                n.r[1] = n.r8(n.r[9] as u32) as u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x15)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = n.r[12] | n.r[1];
                n.r[12] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0x3)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = n.r[12] | n.r[1];
                n.r[12] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[1] = n.r8((n.r[9] as u32).wrapping_sub(0x6)) as u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_sub(0x5)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = n.r[12] | n.r[1];
                n.r[12] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x8), n.r[12] as u32);
                n.r[1] = n.r8((n.r[9] as u32).wrapping_sub(0x4)) as u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_sub(0x3)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = n.r[12] | n.r[1];
                n.r[12] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.r[12] = n.r8((n.r[9] as u32).wrapping_sub(0x2)) as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x10), n.r[12] as u8);
                n.r[12] = n.r8((n.r[9] as u32).wrapping_sub(0x1)) as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x13), n.r[12] as u8);
                cur_pc = 0x802A2D08;
            }
            0x802A2D08 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A2D28; return;
                } else {
                    cur_pc = 0x802A2D10;
                }
            }
            0x802A2D10 => {
                cyc += 6;
                n.r[14] = n.r8(n.r[9] as u32) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[13] as u32).wrapping_sub(0x1), n.r[14] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2D08; return; }
                    cur_pc = 0x802A2D08;
                } else {
                    n.cycles = cyc; n.pc = 0x802A2D28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2d28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2D28 => {
                cyc += 9;
                n.r[13] = n.r8(n.r[9] as u32) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_sub(0x13), n.r[13] as u8);
                n.r[13] = n.r8((n.r[9] as u32).wrapping_sub(0x1)) as u64;
                n.w8((n.r[11] as u32).wrapping_sub(0x10), n.r[13] as u8);
                n.r[13] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[11] as u32).wrapping_sub(0x12), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A2C88; return;
                } else {
                    cur_pc = 0x802A2D4C;
                }
            }
            0x802A2D4C => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF803C0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFDFD4)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2d68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2D68 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4458)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFBBF0)) as i32 as i64 as u64;
                n.fpu_w(32, 0, 0);
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                n.fpu_swc1(0, n.r[9] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE714)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x250C), n.r[9] as u32);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2508), n.r[9] as u32);
                n.r[9] = n.r16(n.r[8] as u32) as u64;
                n.w16(n.r[10] as u32, n.r[9] as u16);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE716)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[9] as u16);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE70C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A2DE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2de8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2DE8 => {
                cyc += 33;
                n.r[9] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x6)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE710)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x8)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE720)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[9] as u16);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0xA)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE722)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[9] as u16);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0xC)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE718)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0xE)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE71C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x10)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE72C)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[9] as u16);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x12)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE72E)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A2E68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2e68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2E68 => {
                cyc += 20;
                n.w16(n.r[10] as u32, n.r[9] as u16);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x14)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE724)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x16)) as u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE728)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFBBEC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFBDB0)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x6B30)) as i32 as i64 as u64;
                n.r[10] = 0x64u64;
                cur_pc = 0x802A2EB4;
            }
            0x802A2EB4 => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x13), n.r[11] as u8);
                let b_taken = n.r[10] != 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2EB4; return; }
                    cur_pc = 0x802A2EB4;
                } else {
                    cur_pc = 0x802A2EC4;
                }
            }
            0x802A2EC4 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7300)) as i32 as i64 as u64;
                n.r[10] = 0xCu64;
                cur_pc = 0x802A2ED0;
            }
            0x802A2ED0 => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x11), n.r[11] as u8);
                let b_taken = n.r[10] != 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2ED0; return; }
                    cur_pc = 0x802A2ED0;
                } else {
                    cur_pc = 0x802A2EE0;
                }
            }
            0x802A2EE0 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD3B8)) as i32 as i64 as u64;
                n.r[10] = 0xCu64;
                n.cycles = cyc; n.pc = 0x802A2EEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2eec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2EEC => {
                cyc += 7;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, n.r[11] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x1), n.r[11] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x2), n.r[11] as u8);
                n.w8((n.r[9] as u32).wrapping_add(0x3), n.r[11] as u8);
                let b_taken = n.r[10] != 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2EEC; return; }
                    cur_pc = 0x802A2EEC;
                } else {
                    cur_pc = 0x802A2F08;
                }
            }
            0x802A2F08 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFBC10)) as i32 as i64 as u64;
                n.r[10] = 0x1Au64;
                cur_pc = 0x802A2F14;
            }
            0x802A2F14 => {
                cyc += 4;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[11] as u32);
                let b_taken = n.r[10] != 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A2F14; return; }
                    cur_pc = 0x802A2F14;
                } else {
                    n.cycles = cyc; n.pc = 0x802A2F24; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2f24(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2F24 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1908), n.r[9] as u32);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x18D0), n.r[10] as u16);
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x18CC), n.r[10] as u16);
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x18CE), n.r[10] as u16);
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x18CA), n.r[10] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7426)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C00), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7805), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7806), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x18C8), 0u64 as u8);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.cycles = cyc; n.pc = 0x802A2FA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a2fa4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A2FA4 => {
                cyc += 25;
                n.w8((n.r[1] as u32).wrapping_sub(0x18C7), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x135), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x901), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF4), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x740C), 0u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x77F8), 0u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780A), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780B), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7810), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7812), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A3008 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[16] = n.r32((n.r[8] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[8] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A3028u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A08E4; return;
            }
            0x802A3028 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a303c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A303C => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[17] = n.r8(n.r[9] as u32) as u64;
                let b_taken = n.r[17] == 0u64;
                if b_taken {
                    cur_pc = 0x802A30C8;
                } else {
                    cur_pc = 0x802A305C;
                }
            }
            0x802A305C => {
                cyc += 21;
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = n.r[12] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x3)) as i8 as i64 as u64;
                n.r[14] = n.r8((n.r[9] as u32).wrapping_add(0x6)) as u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x8)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = n.r[13] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x5)) as i8 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r[14] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x7)) as i8 as i64 as u64;
                n.r[11] = 0xFFu64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = n.r[15] | n.r[1];
                n.r[31] = 0xFFFFFFFF802A30B0u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A396C; return;
            }
            0x802A30B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A30B8u64;
                n.cycles = cyc; n.pc = 0x802B9C50; return;
            }
            0x802A30B8 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x1u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x43DB)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, n.r[10] as u8);
                cur_pc = 0x802A30C8;
            }
            0x802A30C8 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a30dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A30DC => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[4] = 0xFFFFFFFF802F0000u64;
                cur_pc = 0x802A30EC;
            }
            0x802A30EC => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A30F8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80268EE8; return;
            }
            0x802A30F8 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802A311C;
                } else {
                    cur_pc = 0x802A3100;
                }
            }
            0x802A3100 => {
                cyc += 5;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AC1), n.r[2] as u8);
                n.r[31] = 0xFFFFFFFF802A3114u64;
                n.r[11] = 0xFDu64;
                n.cycles = cyc; n.pc = 0x802A396C; return;
            }
            0x802A3114 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A311Cu64;
                n.cycles = cyc; n.pc = 0x802D2570; return;
            }
            0x802A311C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A3134 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[9] as u32) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3184; return;
                } else {
                    cur_pc = 0x802A3154;
                }
            }
            0x802A3154 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x80u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3184; return;
                } else {
                    cur_pc = 0x802A3168;
                }
            }
            0x802A3168 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3170u64;
                n.r[11] = 0xFEu64;
                n.cycles = cyc; n.pc = 0x802A396C; return;
            }
            0x802A3170 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3178u64;
                n.cycles = cyc; n.pc = 0x802B8480; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3178(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3178 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43DC), n.r[10] as u8);
                cur_pc = 0x802A3184;
            }
            0x802A3184 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A3198 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x359F)) as u64;
                cur_pc = 0x802A31A0;
            }
            0x802A31A0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A32B8; return;
                } else {
                    cur_pc = 0x802A31B0;
                }
            }
            0x802A31B0 => {
                cyc += 3;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF802A31BCu64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3582)) as u64;
                n.cycles = cyc; n.pc = 0x802A32CC; return;
            }
            0x802A31BC => {
                cyc += 22;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2504), n.r[18] as u32);
                n.r[3] = n.r32((n.r[18] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[16] = 0x1u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x24FC), n.r[3] as u32);
                n.r[3] = n.r32((n.r[18] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x24F8), n.r[3] as u32);
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2500), n.r[3] as u32);
                n.r[11] = n.r32((n.r[18] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[11] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A3210; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3210(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3210 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[12];
                if b_taken {
                    cur_pc = 0x802A3230;
                } else {
                    cur_pc = 0x802A3218;
                }
            }
            0x802A3218 => {
                cyc += 6;
                n.r[14] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[3] as u32).wrapping_sub(0x4), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A3210; return; }
                    cur_pc = 0x802A3210;
                } else {
                    cur_pc = 0x802A3230;
                }
            }
            0x802A3230 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802A3294;
                } else {
                    cur_pc = 0x802A3238;
                }
            }
            0x802A3238 => {
                cyc += 23;
                n.w16(n.r[3] as u32, n.r[16] as u16);
                n.w16((n.r[3] as u32).wrapping_add(0x2), 0u64 as u16);
                n.w32((n.r[3] as u32).wrapping_add(0x4), 0u32);
                n.w16((n.r[3] as u32).wrapping_add(0x8), 0u64 as u16);
                n.w16((n.r[3] as u32).wrapping_add(0xA), n.r[16] as u16);
                n.w32((n.r[3] as u32).wrapping_add(0xC), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x10), 0u32);
                n.w16((n.r[3] as u32).wrapping_add(0x14), n.r[16] as u16);
                n.w16((n.r[3] as u32).wrapping_add(0x16), 0u64 as u16);
                n.w32((n.r[3] as u32).wrapping_add(0x18), 0u32);
                n.w16((n.r[3] as u32).wrapping_add(0x1C), 0u64 as u16);
                n.w16((n.r[3] as u32).wrapping_add(0x1E), n.r[16] as u16);
                n.w32((n.r[3] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x38), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x3C), 0u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A3230; return; }
                    cur_pc = 0x802A3230;
                } else {
                    cur_pc = 0x802A3294;
                }
            }
            0x802A3294 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[3] as u32);
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[18] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                cur_pc = 0x802A32A4;
            }
            0x802A32A4 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A32B4u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[18] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80295AE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a32b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A32B4 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                cur_pc = 0x802A32B8;
            }
            0x802A32B8 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A32CC => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[16]);
                let b_taken = n.r[11] == n.r[1];
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[17]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A334C; return;
                } else {
                    cur_pc = 0x802A3304;
                }
            }
            0x802A3304 => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3364; return;
                } else {
                    cur_pc = 0x802A3310;
                }
            }
            0x802A3310 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A337C; return;
                } else {
                    cur_pc = 0x802A3318;
                }
            }
            0x802A3318 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3394; return;
                } else {
                    cur_pc = 0x802A3320;
                }
            }
            0x802A3320 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xAu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A33AC; return;
                } else {
                    cur_pc = 0x802A3328;
                }
            }
            0x802A3328 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xDu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A33C4; return;
                } else {
                    cur_pc = 0x802A3330;
                }
            }
            0x802A3330 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A33DC; return;
                } else {
                    cur_pc = 0x802A3338;
                }
            }
            0x802A3338 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A33F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A3340; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3340(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3340 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A340C; return;
                } else {
                    cur_pc = 0x802A3348;
                }
            }
            0x802A3348 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802A3348); return;
            }
            0x802A334C => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x490000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xAC0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x1E00)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3424; return;
                } else {
                    cur_pc = 0x802A3364;
                }
            }
            0x802A3364 => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x490000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x6AD0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x7AF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3424; return;
                } else {
                    cur_pc = 0x802A337C;
                }
            }
            0x802A337C => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x7AF0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF89E0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3424; return;
                } else {
                    cur_pc = 0x802A3394;
                }
            }
            0x802A3394 => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFBCE0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFC480)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3424; return;
                } else {
                    cur_pc = 0x802A33AC;
                }
            }
            0x802A33AC => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFC480)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFE8E0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3424; return;
                } else {
                    cur_pc = 0x802A33C4;
                }
            }
            0x802A33C4 => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFE8E0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFF7A0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3424; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A33DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a33dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A33DC => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x720)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A3424;
                } else {
                    cur_pc = 0x802A33F4;
                }
            }
            0x802A33F4 => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x720)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A3424;
                } else {
                    cur_pc = 0x802A340C;
                }
            }
            0x802A340C => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x1690)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A3424;
                } else {
                    cur_pc = 0x802A3424;
                }
            }
            0x802A3424 => {
                cyc += 7;
                n.r[23] = 0xFFFFFFFF80210000u64;
                n.r[23] = n.r[23] | 0xED00u64;
                n.r[18] = n.r[11];
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = n.r[23];
                n.r[31] = 0xFFFFFFFF802A3440u64;
                n.r[5] = n.r[21];
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            0x802A3440 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = n.r[20];
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[21] as u32);
                n.r[31] = 0xFFFFFFFF802A346Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x802A346C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802A3480u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3480(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3480 => {
                cyc += 7;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80040000u64;
                n.r[4] = n.r[23];
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[6] = n.r[6] | 0xB400u64;
                n.r[31] = 0xFFFFFFFF802A349Cu64;
                n.r[7] = 0xCu64;
                n.cycles = cyc; n.pc = 0x802C4108; return;
            }
            0x802A349C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A34A4u64;
                n.r[7] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802C4108; return;
            }
            0x802A34A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A34ACu64;
                n.cycles = cyc; n.pc = 0x802A44E4; return;
            }
            0x802A34AC => {
                cyc += 10;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[5] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[23] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[23] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A34D4u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A08E4; return;
            }
            0x802A34D4 => {
                cyc += 14;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[18] = n.r[23];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A350C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802A351Cu64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.cycles = cyc; n.pc = 0x802A3824; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a351c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A351C => {
                cyc += 10;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD3F5)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF1), 0u64 as u8);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A3540;
            }
            0x802A3540 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3810; return;
                } else {
                    cur_pc = 0x802A3548;
                }
            }
            0x802A3548 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r64((n.r[15] as u32).wrapping_add(0x4A98));
                n.r[1] = 0x2u64;
                n.r[11] = n.r8(n.r[9] as u32) as u64;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802A3584;
                } else {
                    cur_pc = 0x802A3560;
                }
            }
            0x802A3560 => {
                cyc += 3;
                n.r[1] = n.r64((n.r[1] as u32).wrapping_sub(0x2778));
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A3584;
                } else {
                    cur_pc = 0x802A356C;
                }
            }
            0x802A356C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x698C)) as u64;
                let b_taken = n.r[15] == n.r[11];
                if b_taken {
                    cur_pc = 0x802A3584;
                } else {
                    cur_pc = 0x802A357C;
                }
            }
            0x802A357C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A3540; return; }
                    cur_pc = 0x802A3540;
                } else {
                    cur_pc = 0x802A3584;
                }
            }
            0x802A3584 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A35B4; return;
                } else {
                    cur_pc = 0x802A3590;
                }
            }
            0x802A3590 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x80u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A35B4; return;
                } else {
                    cur_pc = 0x802A35A4;
                }
            }
            0x802A35A4 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A35B4; return;
                } else {
                    cur_pc = 0x802A35AC;
                }
            }
            0x802A35AC => {
                cyc += 3;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x43D4)) as u64;
                n.cycles = cyc; n.pc = 0x802A35B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a35b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A35B4 => {
                cyc += 3;
                n.r[1] = 0x6u64;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x7u64;
                if b_taken {
                    cur_pc = 0x802A35E0;
                } else {
                    cur_pc = 0x802A35C0;
                }
            }
            0x802A35C0 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xBu64;
                if b_taken {
                    cur_pc = 0x802A35E0;
                } else {
                    cur_pc = 0x802A35C8;
                }
            }
            0x802A35C8 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x11u64;
                if b_taken {
                    cur_pc = 0x802A35E0;
                } else {
                    cur_pc = 0x802A35D0;
                }
            }
            0x802A35D0 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x12u64;
                if b_taken {
                    cur_pc = 0x802A35E0;
                } else {
                    cur_pc = 0x802A35D8;
                }
            }
            0x802A35D8 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A35EC;
                } else {
                    cur_pc = 0x802A35E0;
                }
            }
            0x802A35E0 => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF1), n.r[15] as u8);
                cur_pc = 0x802A35EC;
            }
            0x802A35EC => {
                cyc += 21;
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as i8 as i64 as u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.r[19] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = n.r[15] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x3)) as i8 as i64 as u64;
                n.r[16] = n.r8((n.r[9] as u32).wrapping_add(0x6)) as u64;
                n.r[17] = n.r8((n.r[9] as u32).wrapping_add(0x8)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[19] = n.r[19] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x5)) as i8 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[16] = n.r[16] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x7)) as i8 as i64 as u64;
                n.r[16] = ((n.r[16] as u32) << 5) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A3640u64;
                n.r[17] = n.r[17] | n.r[1];
                n.cycles = cyc; n.pc = 0x802A396C; return;
            }
            0x802A3640 => {
                cyc += 2;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3658; return;
                } else {
                    cur_pc = 0x802A3648;
                }
            }
            0x802A3648 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3650u64;
                n.cycles = cyc; n.pc = 0x802AE370; return;
            }
            0x802A3650 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A3658; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3658(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3658 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A3674;
                } else {
                    cur_pc = 0x802A3664;
                }
            }
            0x802A3664 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A366Cu64;
                n.cycles = cyc; n.pc = 0x802AFC60; return;
            }
            0x802A366C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A3674;
                }
            }
            0x802A3674 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A3690;
                } else {
                    cur_pc = 0x802A3680;
                }
            }
            0x802A3680 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3688u64;
                n.cycles = cyc; n.pc = 0x802B0DA0; return;
            }
            0x802A3688 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A3690;
                }
            }
            0x802A3690 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A36AC;
                } else {
                    cur_pc = 0x802A369C;
                }
            }
            0x802A369C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A36A4u64;
                n.cycles = cyc; n.pc = 0x802B29C0; return;
            }
            0x802A36A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A36AC;
                }
            }
            0x802A36AC => {
                cyc += 3;
                n.r[1] = 0x4u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A36C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A36B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a36b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A36B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A36C0u64;
                n.cycles = cyc; n.pc = 0x802B4100; return;
            }
            0x802A36C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A36C8;
                }
            }
            0x802A36C8 => {
                cyc += 3;
                n.r[1] = 0x5u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A36E4;
                } else {
                    cur_pc = 0x802A36D4;
                }
            }
            0x802A36D4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A36DCu64;
                n.cycles = cyc; n.pc = 0x802B5900; return;
            }
            0x802A36DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A36E4;
                }
            }
            0x802A36E4 => {
                cyc += 3;
                n.r[1] = 0x6u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A3700;
                } else {
                    cur_pc = 0x802A36F0;
                }
            }
            0x802A36F0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A36F8u64;
                n.cycles = cyc; n.pc = 0x802BAD80; return;
            }
            0x802A36F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A3700;
                }
            }
            0x802A3700 => {
                cyc += 3;
                n.r[1] = 0x7u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A371C; return;
                } else {
                    cur_pc = 0x802A370C;
                }
            }
            0x802A370C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3714u64;
                n.cycles = cyc; n.pc = 0x802BBA60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3714(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3714 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A371C;
                }
            }
            0x802A371C => {
                cyc += 3;
                n.r[1] = 0x8u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A3738;
                } else {
                    cur_pc = 0x802A3728;
                }
            }
            0x802A3728 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3730u64;
                n.cycles = cyc; n.pc = 0x802B7340; return;
            }
            0x802A3730 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A3738;
                }
            }
            0x802A3738 => {
                cyc += 3;
                n.r[1] = 0x9u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A3754;
                } else {
                    cur_pc = 0x802A3744;
                }
            }
            0x802A3744 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A374Cu64;
                n.cycles = cyc; n.pc = 0x802C5120; return;
            }
            0x802A374C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A3754;
                }
            }
            0x802A3754 => {
                cyc += 3;
                n.r[1] = 0xAu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3770; return;
                } else {
                    cur_pc = 0x802A3760;
                }
            }
            0x802A3760 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3768u64;
                n.cycles = cyc; n.pc = 0x802C9B90; return;
            }
            0x802A3768 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A3770; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3770(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3770 => {
                cyc += 3;
                n.r[1] = 0xBu64;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x11u64;
                if b_taken {
                    cur_pc = 0x802A378C;
                } else {
                    cur_pc = 0x802A377C;
                }
            }
            0x802A377C => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x12u64;
                if b_taken {
                    cur_pc = 0x802A378C;
                } else {
                    cur_pc = 0x802A3784;
                }
            }
            0x802A3784 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A379C;
                } else {
                    cur_pc = 0x802A378C;
                }
            }
            0x802A378C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3794u64;
                n.cycles = cyc; n.pc = 0x802C80D0; return;
            }
            0x802A3794 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A379C;
                }
            }
            0x802A379C => {
                cyc += 3;
                n.r[1] = 0xDu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A37B8;
                } else {
                    cur_pc = 0x802A37A8;
                }
            }
            0x802A37A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A37B0u64;
                n.cycles = cyc; n.pc = 0x802CB720; return;
            }
            0x802A37B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A37B8;
                }
            }
            0x802A37B8 => {
                cyc += 3;
                n.r[1] = 0xEu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A37D4; return;
                } else {
                    cur_pc = 0x802A37C4;
                }
            }
            0x802A37C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A37CCu64;
                n.cycles = cyc; n.pc = 0x802CC920; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a37cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A37CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A37D4;
                }
            }
            0x802A37D4 => {
                cyc += 3;
                n.r[1] = 0xFu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A37F0;
                } else {
                    cur_pc = 0x802A37E0;
                }
            }
            0x802A37E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A37E8u64;
                n.cycles = cyc; n.pc = 0x802CF6A0; return;
            }
            0x802A37E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A37F0;
                }
            }
            0x802A37F0 => {
                cyc += 3;
                n.r[1] = 0x10u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802A380C;
                } else {
                    cur_pc = 0x802A37FC;
                }
            }
            0x802A37FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3804u64;
                n.cycles = cyc; n.pc = 0x802D07E0; return;
            }
            0x802A3804 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3540; return;
                } else {
                    cur_pc = 0x802A380C;
                }
            }
            0x802A380C => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802A380C); return;
            }
            0x802A3810 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A3824 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[16]);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A385C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a385c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A385C => {
                cyc += 4;
                n.r[11] = n.r8(n.r[9] as u32) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A385C; return; }
                    cur_pc = 0x802A385C;
                } else {
                    cur_pc = 0x802A386C;
                }
            }
            0x802A386C => {
                cyc += 18;
                n.r[1] = n.r8((n.r[9] as u32).wrapping_sub(0x8)) as i8 as i64 as u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_sub(0x7)) as u64;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_sub(0x5)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = n.r[12] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_sub(0x6)) as i8 as i64 as u64;
                n.r[14] = n.r8((n.r[9] as u32).wrapping_sub(0x3)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF7)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = n.r[13] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x5)) as i8 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r[14] | n.r[1];
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A38B0;
            }
            0x802A38B0 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3940; return;
                } else {
                    cur_pc = 0x802A38B8;
                }
            }
            0x802A38B8 => {
                cyc += 3;
                n.r[16] = n.r8(n.r[9] as u32) as u64;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3938; return;
                } else {
                    cur_pc = 0x802A38C4;
                }
            }
            0x802A38C4 => {
                cyc += 6;
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as i8 as i64 as u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = n.r[15] | n.r[1];
                let b_taken = n.r[15] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3938; return;
                } else {
                    cur_pc = 0x802A38DC;
                }
            }
            0x802A38DC => {
                cyc += 6;
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x3)) as i8 as i64 as u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = n.r[15] | n.r[1];
                let b_taken = n.r[15] != n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3938; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A38F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a38f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A38F4 => {
                cyc += 6;
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x5)) as i8 as i64 as u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x6)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = n.r[15] | n.r[1];
                let b_taken = n.r[15] != n.r[14];
                if b_taken {
                    cur_pc = 0x802A3938;
                } else {
                    cur_pc = 0x802A390C;
                }
            }
            0x802A390C => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x802A3930;
                } else {
                    cur_pc = 0x802A3920;
                }
            }
            0x802A3920 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x802A3930;
                } else {
                    cur_pc = 0x802A3928;
                }
            }
            0x802A3928 => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x43D4)) as u64;
                cur_pc = 0x802A3930;
            }
            0x802A3930 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x18C6), n.r[16] as u8);
                cur_pc = 0x802A3938;
            }
            0x802A3938 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x9)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A38B0; return;
                } else {
                    cur_pc = 0x802A3940;
                }
            }
            0x802A3940 => {
                cyc += 11;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a396c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A396C => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[17]);
                let b_taken = n.r[11] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[19]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3A5C; return;
                } else {
                    cur_pc = 0x802A39A4;
                }
            }
            0x802A39A4 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3A74; return;
                } else {
                    cur_pc = 0x802A39B0;
                }
            }
            0x802A39B0 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x10u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3A8C; return;
                } else {
                    cur_pc = 0x802A39B8;
                }
            }
            0x802A39B8 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3AA4; return;
                } else {
                    cur_pc = 0x802A39C0;
                }
            }
            0x802A39C0 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3ABC; return;
                } else {
                    cur_pc = 0x802A39C8;
                }
            }
            0x802A39C8 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3AD4; return;
                } else {
                    cur_pc = 0x802A39D0;
                }
            }
            0x802A39D0 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x6u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3AEC; return;
                } else {
                    cur_pc = 0x802A39D8;
                }
            }
            0x802A39D8 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x7u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3B04; return;
                } else {
                    cur_pc = 0x802A39E0;
                }
            }
            0x802A39E0 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3B1C; return;
                } else {
                    cur_pc = 0x802A39E8;
                }
            }
            0x802A39E8 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3B34; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A39F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a39f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A39F0 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xAu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3B4C; return;
                } else {
                    cur_pc = 0x802A39F8;
                }
            }
            0x802A39F8 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xBu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3B64; return;
                } else {
                    cur_pc = 0x802A3A00;
                }
            }
            0x802A3A00 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x11u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3B7C; return;
                } else {
                    cur_pc = 0x802A3A08;
                }
            }
            0x802A3A08 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x12u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3B7C; return;
                } else {
                    cur_pc = 0x802A3A10;
                }
            }
            0x802A3A10 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xDu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3B7C; return;
                } else {
                    cur_pc = 0x802A3A18;
                }
            }
            0x802A3A18 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3B94; return;
                } else {
                    cur_pc = 0x802A3A20;
                }
            }
            0x802A3A20 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3BAC; return;
                } else {
                    cur_pc = 0x802A3A28;
                }
            }
            0x802A3A28 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3BC4; return;
                } else {
                    cur_pc = 0x802A3A30;
                }
            }
            0x802A3A30 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3BDC; return;
                } else {
                    cur_pc = 0x802A3A38;
                }
            }
            0x802A3A38 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFDu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3BF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A3A40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3a40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3A40 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x96u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C0C; return;
                } else {
                    cur_pc = 0x802A3A48;
                }
            }
            0x802A3A48 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x98u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C24; return;
                } else {
                    cur_pc = 0x802A3A50;
                }
            }
            0x802A3A50 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C3C; return;
                } else {
                    cur_pc = 0x802A3A58;
                }
            }
            0x802A3A58 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802A3A58); return;
            }
            0x802A3A5C => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x490000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x1E00)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x29D0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3A74;
                }
            }
            0x802A3A74 => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x490000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x29D0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x4390)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3A8C;
                }
            }
            0x802A3A8C => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x490000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x4390)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x6AD0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3AA4;
                }
            }
            0x802A3AA4 => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x1690)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x4120)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3ABC;
                }
            }
            0x802A3ABC => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x490000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xAC0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x1E00)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3AD4;
                }
            }
            0x802A3AD4 => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x490000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x6AD0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x7AF0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A3AEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3aec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3AEC => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x7AF0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF89E0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3B04;
                }
            }
            0x802A3B04 => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFAD20)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3B1C;
                }
            }
            0x802A3B1C => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFB630)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFBCE0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3B34;
                }
            }
            0x802A3B34 => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFBCE0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFC480)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3B4C;
                }
            }
            0x802A3B4C => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFC480)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFE8E0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3B64;
                }
            }
            0x802A3B64 => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFE8E0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFF7A0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3B7C;
                }
            }
            0x802A3B7C => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFF7A0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A3B94; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3b94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3B94 => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x720)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3BAC;
                }
            }
            0x802A3BAC => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x720)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3BC4;
                }
            }
            0x802A3BC4 => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x1000)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x1690)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3BDC;
                }
            }
            0x802A3BDC => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF89E0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFF9690)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3BF4;
                }
            }
            0x802A3BF4 => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFF9690)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFAD20)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3C0C;
                }
            }
            0x802A3C0C => {
                cyc += 6;
                n.r[20] = 0x4A0000u64;
                n.r[21] = 0x4A0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x4120)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x5660)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    cur_pc = 0x802A3C24;
                }
            }
            0x802A3C24 => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x490000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x3C0)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xAC0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3C54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A3C3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3c3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3C3C => {
                cyc += 6;
                n.r[20] = 0x490000u64;
                n.r[21] = 0x490000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFE90)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x3C0)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802A3C54;
                } else {
                    cur_pc = 0x802A3C54;
                }
            }
            0x802A3C54 => {
                cyc += 7;
                n.r[23] = 0xFFFFFFFF80210000u64;
                n.r[23] = n.r[23] | 0xED00u64;
                n.r[18] = n.r[11];
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = n.r[23];
                n.r[31] = 0xFFFFFFFF802A3C70u64;
                n.r[5] = n.r[21];
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            0x802A3C70 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF80310000u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = n.r[20];
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[23] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[21] as u32);
                n.r[31] = 0xFFFFFFFF802A3C9Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x802A3C9C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802A3CB0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802A3CB0 => {
                cyc += 7;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80040000u64;
                n.r[4] = n.r[23];
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[6] = n.r[6] | 0xB400u64;
                n.r[31] = 0xFFFFFFFF802A3CCCu64;
                n.r[7] = 0xCu64;
                n.cycles = cyc; n.pc = 0x802C4108; return;
            }
            0x802A3CCC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3CD4u64;
                n.r[7] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802C4108; return;
            }
            0x802A3CD4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3CDCu64;
                n.cycles = cyc; n.pc = 0x802A44E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3cdc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3CDC => {
                cyc += 10;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[5] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[23] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[23] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A3D04u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029DF78; return;
            }
            0x802A3D04 => {
                cyc += 5;
                n.r[16] = n.r32((n.r[23] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[23] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802A3D18u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[23] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A08E4; return;
            }
            0x802A3D18 => {
                cyc += 15;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[18] = n.r[23];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3d54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3D54 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[10] = n.r16((n.r[8] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.mult(n.r[10] as i32, n.r[11] as i32);
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDCA8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[13] = n.r[9];
                n.r[28] = 0x0u64;
                n.r[10] = n.lo;
                cur_pc = 0x802A3D98;
            }
            0x802A3D98 => {
                cyc += 7;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.lwl(n.r[14], n.r[13] as u32);
                n.r[14] = n.lwr(n.r[14], (n.r[13] as u32).wrapping_add(0x3));
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A3DB0;
            }
            0x802A3DB0 => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[13];
                if b_taken {
                    cur_pc = 0x802A3DD0;
                } else {
                    cur_pc = 0x802A3DB8;
                }
            }
            0x802A3DB8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3DC0u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x14)) as u64;
                n.cycles = cyc; n.pc = 0x802A41B0; return;
            }
            0x802A3DC0 => {
                cyc += 4;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x15)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x16)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_sub(0x7), n.r[15] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A3DB0; return; }
                    cur_pc = 0x802A3DB0;
                } else {
                    cur_pc = 0x802A3DD0;
                }
            }
            0x802A3DD0 => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A3D98; return; }
                    cur_pc = 0x802A3D98;
                } else {
                    cur_pc = 0x802A3DDC;
                }
            }
            0x802A3DDC => {
                cyc += 7;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[12] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3df8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3DF8 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[10] = n.r16((n.r[8] as u32).wrapping_add(0x10)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.mult(n.r[10] as i32, n.r[11] as i32);
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDE40)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[13] = n.r[9];
                n.r[28] = 0x0u64;
                n.r[10] = n.lo;
                cur_pc = 0x802A3E3C;
            }
            0x802A3E3C => {
                cyc += 7;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.lwl(n.r[14], n.r[13] as u32);
                n.r[14] = n.lwr(n.r[14], (n.r[13] as u32).wrapping_add(0x3));
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A3E54;
            }
            0x802A3E54 => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[13];
                if b_taken {
                    cur_pc = 0x802A3E74;
                } else {
                    cur_pc = 0x802A3E5C;
                }
            }
            0x802A3E5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802A3E64u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x14)) as u64;
                n.cycles = cyc; n.pc = 0x802A41B0; return;
            }
            0x802A3E64 => {
                cyc += 4;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x15)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x16)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[12] as u32).wrapping_sub(0x7), n.r[15] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A3E54; return; }
                    cur_pc = 0x802A3E54;
                } else {
                    cur_pc = 0x802A3E74;
                }
            }
            0x802A3E74 => {
                cyc += 3;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A3E3C; return; }
                    cur_pc = 0x802A3E3C;
                } else {
                    cur_pc = 0x802A3E80;
                }
            }
            0x802A3E80 => {
                cyc += 7;
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[12] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3e9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3E9C => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.r[28] = 0x1u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFD310)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x2CF8), n.r[12] as u32);
                cur_pc = 0x802A3ED4;
            }
            0x802A3ED4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3F50; return;
                } else {
                    cur_pc = 0x802A3EDC;
                }
            }
            0x802A3EDC => {
                cyc += 8;
                n.r[9] = n.r8(n.r[13] as u32) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0xF9), n.r[9] as u8);
                n.r[9] = n.r8((n.r[13] as u32).wrapping_sub(0x1)) as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8(n.r[11] as u32, n.r[9] as u8);
                cur_pc = 0x802A3EF8;
            }
            0x802A3EF8 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802A3F18;
                } else {
                    cur_pc = 0x802A3F00;
                }
            }
            0x802A3F00 => {
                cyc += 6;
                n.r[14] = n.r8(n.r[13] as u32) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[15] as u32).wrapping_sub(0x1), n.r[14] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802A3EF8; return; }
                    cur_pc = 0x802A3EF8;
                } else {
                    cur_pc = 0x802A3F18;
                }
            }
            0x802A3F18 => {
                cyc += 5;
                n.r[14] = n.r8(n.r[13] as u32) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0xF8), n.r[14] as u8);
                cur_pc = 0x802A3F28;
            }
            0x802A3F28 => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3F48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A3F30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3f30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3F30 => {
                cyc += 4;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF802A3F40u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A41B0; return;
            }
            0x802A3F40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3F28; return;
                } else {
                    cur_pc = 0x802A3F48;
                }
            }
            0x802A3F48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A3ED4; return;
                } else {
                    cur_pc = 0x802A3F50;
                }
            }
            0x802A3F50 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFDAF0)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[11] as u32);
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD30C)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[12] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[12] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802A3F80 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[30] = 0xFFFFFFFF803C0000u64;
                n.r[28] = 0x1u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC1D0)) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0xFFFF9890)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802A3FB0;
            }
            0x802A3FB0 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A413C; return;
                } else {
                    cur_pc = 0x802A3FB8;
                }
            }
            0x802A3FB8 => {
                cyc += 9;
                n.r[12] = n.r8(n.r[9] as u32) as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0xC4), n.r[12] as u8);
                n.r[12] = n.r8((n.r[9] as u32).wrapping_sub(0x2)) as u64;
                n.w8((n.r[11] as u32).wrapping_add(0xC5), n.r[12] as u8);
                n.r[13] = n.r8((n.r[9] as u32).wrapping_sub(0x1)) as u64;
                let b_taken = n.r[12] != 0u64;
                n.w8((n.r[11] as u32).wrapping_add(0xC6), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802A4090; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802A3FDC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802a3fdc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802A3FDC => {
                cyc += 33;
                n.r[1] = n.r8(n.r[9] as u32) as i8 as i64 as u64;
                n.r[15] = n.r8((n.r[9] as u32).wrapping_add(0x1)) as u64;
                n.r[16] = n.r8((n.r[9] as u32).wrapping_add(0x3)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[15] = n.r[15] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as i8 as i64 as u64;
                n.r[17] = n.r8((n.r[9] as u32).wrapping_add(0x5)) as u64;
                n.r[18] = n.r8((n.r[9] as u32).wrapping_add(0x7)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[16] = n.r[16] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as i8 as i64 as u64;
                n.r[19] = n.r8((n.r[9] as u32).wrapping_add(0x9)) as u64;
                n.r[20] = n.r8((n.r[9] as u32).wrapping_add(0xB)) as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[17] = n.r[17] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x6)) as i8 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 5) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[18] = n.r[18] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0x8)) as i8 as i64 as u64;
                n.r[17] = ((n.r[17] as u32) << 5) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[19] = n.r[19] | n.r[1];
                n.r[1] = n.r8((n.r[9] as u32).wrapping_add(0xA)) as i8 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 5) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 8) as i32 as i64 as u64;
                n.r[20] = n.r[20] | n.r[1];
                n.r[20] = ((n.r[20] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802A405C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

