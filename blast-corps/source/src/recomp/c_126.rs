// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802E2FE0 {
            if v_pc < 0x802E2750 {
                if v_pc < 0x802E2394 {
                    if v_pc < 0x802E21EC {
                        if v_pc >= 0x802E2000 && v_pc <= 0x802E2094 { f_802e2000(n); }
                        else                         if v_pc >= 0x802E20AC && v_pc <= 0x802E2114 { f_802e20ac(n); }
                        else                         if v_pc >= 0x802E213C && v_pc <= 0x802E21DC { f_802e213c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E21EC && v_pc <= 0x802E2280 { f_802e21ec(n); }
                        else                         if v_pc >= 0x802E2284 && v_pc <= 0x802E2320 { f_802e2284(n); }
                        else                         if v_pc >= 0x802E2330 && v_pc <= 0x802E238C { f_802e2330(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802E2534 {
                        if v_pc >= 0x802E2394 && v_pc <= 0x802E23FC { f_802e2394(n); }
                        else                         if v_pc >= 0x802E2418 && v_pc <= 0x802E24B4 { f_802e2418(n); }
                        else                         if v_pc >= 0x802E24BC && v_pc <= 0x802E252C { f_802e24bc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E2534 && v_pc <= 0x802E2588 { f_802e2534(n); }
                        else                         if v_pc >= 0x802E2594 && v_pc <= 0x802E2624 { f_802e2594(n); }
                        else                         if v_pc >= 0x802E262C && v_pc <= 0x802E26BC { f_802e262c(n); }
                        else                         if v_pc >= 0x802E26C4 && v_pc <= 0x802E2748 { f_802e26c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802E2B6C {
                    if v_pc < 0x802E28F4 {
                        if v_pc >= 0x802E2750 && v_pc <= 0x802E27BC { f_802e2750(n); }
                        else                         if v_pc >= 0x802E27D0 && v_pc <= 0x802E2860 { f_802e27d0(n); }
                        else                         if v_pc >= 0x802E2868 && v_pc <= 0x802E28F0 { f_802e2868(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E28F4 && v_pc <= 0x802E2934 { f_802e28f4(n); }
                        else                         if v_pc >= 0x802E2988 && v_pc <= 0x802E2A24 { f_802e2988(n); }
                        else                         if v_pc >= 0x802E2A30 && v_pc <= 0x802E2AA0 { f_802e2a30(n); }
                        else                         if v_pc >= 0x802E2AC4 && v_pc <= 0x802E2B5C { f_802e2ac4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802E2D60 {
                        if v_pc >= 0x802E2B6C && v_pc <= 0x802E2BC8 { f_802e2b6c(n); }
                        else                         if v_pc >= 0x802E2C18 && v_pc <= 0x802E2CA8 { f_802e2c18(n); }
                        else                         if v_pc >= 0x802E2CC4 && v_pc <= 0x802E2D48 { f_802e2cc4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E2D60 && v_pc <= 0x802E2E14 { f_802e2d60(n); }
                        else                         if v_pc >= 0x802E2E1C && v_pc <= 0x802E2EB0 { f_802e2e1c(n); }
                        else                         if v_pc >= 0x802E2EC0 && v_pc <= 0x802E2F3C { f_802e2ec0(n); }
                        else                         if v_pc >= 0x802E2F40 && v_pc <= 0x802E2FD0 { f_802e2f40(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802E3850 {
                if v_pc < 0x802E341C {
                    if v_pc < 0x802E31AC {
                        if v_pc >= 0x802E2FE0 && v_pc <= 0x802E3064 { f_802e2fe0(n); }
                        else                         if v_pc >= 0x802E3070 && v_pc <= 0x802E30FC { f_802e3070(n); }
                        else                         if v_pc >= 0x802E3108 && v_pc <= 0x802E31A0 { f_802e3108(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E31AC && v_pc <= 0x802E3244 { f_802e31ac(n); }
                        else                         if v_pc >= 0x802E3254 && v_pc <= 0x802E32D0 { f_802e3254(n); }
                        else                         if v_pc >= 0x802E32D8 && v_pc <= 0x802E3354 { f_802e32d8(n); }
                        else                         if v_pc >= 0x802E3374 && v_pc <= 0x802E3400 { f_802e3374(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802E35F8 {
                        if v_pc >= 0x802E341C && v_pc <= 0x802E3494 { f_802e341c(n); }
                        else                         if v_pc >= 0x802E34B0 && v_pc <= 0x802E3520 { f_802e34b0(n); }
                        else                         if v_pc >= 0x802E354C && v_pc <= 0x802E35C0 { f_802e354c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E35F8 && v_pc <= 0x802E3670 { f_802e35f8(n); }
                        else                         if v_pc >= 0x802E3694 && v_pc <= 0x802E3708 { f_802e3694(n); }
                        else                         if v_pc >= 0x802E3738 && v_pc <= 0x802E37AC { f_802e3738(n); }
                        else                         if v_pc >= 0x802E37C0 && v_pc <= 0x802E3844 { f_802e37c0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802E3CA4 {
                    if v_pc < 0x802E3A30 {
                        if v_pc >= 0x802E3850 && v_pc <= 0x802E38E0 { f_802e3850(n); }
                        else                         if v_pc >= 0x802E38F0 && v_pc <= 0x802E398C { f_802e38f0(n); }
                        else                         if v_pc >= 0x802E3990 && v_pc <= 0x802E3A28 { f_802e3990(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E3A30 && v_pc <= 0x802E3AC0 { f_802e3a30(n); }
                        else                         if v_pc >= 0x802E3ADC && v_pc <= 0x802E3B5C { f_802e3adc(n); }
                        else                         if v_pc >= 0x802E3B78 && v_pc <= 0x802E3BFC { f_802e3b78(n); }
                        else                         if v_pc >= 0x802E3C00 && v_pc <= 0x802E3C84 { f_802e3c00(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802E3E44 {
                        if v_pc >= 0x802E3CA4 && v_pc <= 0x802E3D14 { f_802e3ca4(n); }
                        else                         if v_pc >= 0x802E3D24 && v_pc <= 0x802E3D84 { f_802e3d24(n); }
                        else                         if v_pc >= 0x802E3DA0 && v_pc <= 0x802E3E34 { f_802e3da0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802E3E44 && v_pc <= 0x802E3EB4 { f_802e3e44(n); }
                        else                         if v_pc >= 0x802E3ECC && v_pc <= 0x802E3F38 { f_802e3ecc(n); }
                        else                         if v_pc >= 0x802E3F70 && v_pc <= 0x802E3FF4 { f_802e3f70(n); }
                        else                         if v_pc >= 0x802E3FF8 && v_pc <= 0x802E3FF8 { f_802e3ff8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802E2000 || nxt > 0x802E3FF8 { return; }
    }
}

pub fn f_802e2000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2000 => {
                cyc += 28;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[22] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[21] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[20] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[19] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = 0x2000000u64;
                n.r[2] = ((n.r[6] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = 0x2000000u64;
                n.r[14] = n.r[14] | 0x6C0u64;
                n.r[15] = n.r[15] | 0x800u64;
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.w32((n.r[8] as u32).wrapping_add(0xC), n.r[2] as u32);
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[20] = n.r[6];
                n.r[21] = n.r[5];
                n.r[22] = n.r[7];
                n.r[19] = n.r[4];
                n.r[16] = 0u64;
                let b_taken = (n.r[24] as i64) <= 0;
                n.r[18] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E20AC; return;
                } else {
                    cur_pc = 0x802E2070;
                }
            }
            0x802E2070 => {
                cyc += 2;
                n.r[17] = n.r[3];
                cur_pc = 0x802E2074;
            }
            0x802E2074 => {
                cyc += 8;
                n.r[4] = n.r32(n.r[17] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[18] as u32);
                n.r[5] = n.r[21];
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r[20];
                n.r[7] = n.r[22];
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E2094u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2094 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[19] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[18] = n.r[2];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2074; return; }
                    cur_pc = 0x802E2074;
                } else {
                    n.cycles = cyc; n.pc = 0x802E20AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e20ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E20AC => {
                cyc += 11;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[2] = n.r[18];
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[21] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E20E0 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[5] == n.r[1];
                n.r[2] = 0u64;
                if b_taken {
                    cur_pc = 0x802E2100;
                } else {
                    cur_pc = 0x802E20EC;
                }
            }
            0x802E20EC => {
                cyc += 3;
                n.r[1] = 0x6u64;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    n.w32((n.r[4] as u32).wrapping_add(0x14), n.r[6] as u32);
                    cur_pc = 0x802E210C;
                } else {
                    cur_pc = 0x802E20F8;
                }
            }
            0x802E20F8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2100 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[4] as u32, n.r[6] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2108 => {
                cyc += 2;
                n.w32((n.r[4] as u32).wrapping_add(0x14), n.r[6] as u32);
                cur_pc = 0x802E210C;
            }
            0x802E210C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2114 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.r[31] = 0xFFFFFFFF802E213Cu64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e213c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E213C => {
                cyc += 25;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[3] = 0x8000000u64;
                n.r[10] = 0x4400000u64;
                n.r[24] = ((n.r[6] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r[24] & 0xFFFFu64;
                n.r[10] = n.r[10] | 0x580u64;
                n.r[9] = 0xD000000u64;
                n.r[12] = n.r[11] & 0xFFFFu64;
                n.r[13] = 0x6000000u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x10), n.r[3] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x4), n.r[15] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E21A0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.r[31] = 0xFFFFFFFF802E21C0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802E21C0 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2238; return;
                } else {
                    cur_pc = 0x802E21DC;
                }
            }
            0x802E21DC => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2210; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E21EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e21ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E21EC => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80300000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7770)) as i32 as i64 as u64;
                n.r[8] = 0x8u64;
                n.w16((n.r[9] as u32).wrapping_add(0x10), n.r[8] as u16);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E2208u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DC0A0; return;
            }
            0x802E2208 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802E2220;
                } else {
                    cur_pc = 0x802E2210;
                }
            }
            0x802E2210 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E2218u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802E2218 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E22DC; return;
                } else {
                    cur_pc = 0x802E2220;
                }
            }
            0x802E2220 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E21DC; return;
                } else {
                    cur_pc = 0x802E2238;
                }
            }
            0x802E2238 => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.div(n.r[25] as i32, n.r[15] as i32);
                n.r[8] = n.hi;
                n.w32((n.r[13] as u32).wrapping_add(0xC), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802E226C;
                } else {
                    cur_pc = 0x802E2268;
                }
            }
            0x802E2268 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802E2268); return;
            }
            0x802E226C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2284; return;
                } else {
                    cur_pc = 0x802E2278;
                }
            }
            0x802E2278 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2284; return;
                } else {
                    cur_pc = 0x802E2280;
                }
            }
            0x802E2280 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802E2280); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2284(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2284 => {
                cyc += 14;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x8), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802E22D0;
                } else {
                    cur_pc = 0x802E22BC;
                }
            }
            0x802E22BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E22C4u64;
                n.r[4] = n.r[13];
                n.cycles = cyc; n.pc = 0x802DC178; return;
            }
            0x802E22C4 => {
                cyc += 3;
                n.r[17] = n.r[2];
                n.r[31] = 0xFFFFFFFF802E22D0u64;
                n.r[4] = n.r[17];
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            0x802E22D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E22D8u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802E22D8 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802E22DC;
            }
            0x802E22DC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E22F0 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x65A0)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802E2308;
                } else {
                    cur_pc = 0x802E2300;
                }
            }
            0x802E2300 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2308 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x65A8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2320 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF80300000u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x6E30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2330(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2330 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4040000u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2340 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                n.r[7] = n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E23AC; return;
                } else {
                    cur_pc = 0x802E2348;
                }
            }
            0x802E2348 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[5];
                n.r[1] = if (n.r[5] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E23AC; return;
                } else {
                    cur_pc = 0x802E2350;
                }
            }
            0x802E2350 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[1] = if (n.r[6] as i64) < (16i64) { 1 } else { 0 };
                    cur_pc = 0x802E2374;
                } else {
                    cur_pc = 0x802E2358;
                }
            }
            0x802E2358 => {
                cyc += 4;
                n.r[2] = ((n.r[4] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.r[1] = if (n.r[6] as i64) < (16i64) { 1 } else { 0 };
                    cur_pc = 0x802E2374;
                } else {
                    cur_pc = 0x802E2368;
                }
            }
            0x802E2368 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[1] = if (n.r[6] as i64) < (16i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E24D8; return;
                } else {
                    cur_pc = 0x802E2370;
                }
            }
            0x802E2370 => {
                cyc += 2;
                n.r[1] = if (n.r[6] as i64) < (16i64) { 1 } else { 0 };
                cur_pc = 0x802E2374;
            }
            0x802E2374 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802E238C;
                } else {
                    cur_pc = 0x802E237C;
                }
            }
            0x802E237C => {
                cyc += 4;
                n.r[2] = n.r[4] & 0x3u64;
                n.r[3] = n.r[5] & 0x3u64;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E23B4; return;
                } else {
                    cur_pc = 0x802E238C;
                }
            }
            0x802E238C => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E23AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E2394; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2394(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2394 => {
                cyc += 2;
                n.r[3] = ((n.r[4] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802E2398;
            }
            0x802E2398 => {
                cyc += 5;
                n.r[2] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[3];
                n.w8((n.r[5] as u32).wrapping_sub(0x1), n.r[2] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2398; return; }
                    cur_pc = 0x802E2398;
                } else {
                    cur_pc = 0x802E23AC;
                }
            }
            0x802E23AC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[7];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E23B4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2418; return;
                } else {
                    cur_pc = 0x802E23BC;
                }
            }
            0x802E23BC => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x802E23FC;
                } else {
                    cur_pc = 0x802E23C4;
                }
            }
            0x802E23C4 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.r[2] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                    cur_pc = 0x802E23E8;
                } else {
                    cur_pc = 0x802E23CC;
                }
            }
            0x802E23CC => {
                cyc += 6;
                n.r[2] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[5] as u32).wrapping_sub(0x1), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2418; return;
                } else {
                    cur_pc = 0x802E23E4;
                }
            }
            0x802E23E4 => {
                cyc += 2;
                n.r[2] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                cur_pc = 0x802E23E8;
            }
            0x802E23E8 => {
                cyc += 5;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[5] as u32).wrapping_sub(0x2), n.r[2] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2418; return;
                } else {
                    cur_pc = 0x802E23FC;
                }
            }
            0x802E23FC => {
                cyc += 8;
                n.r[2] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[3] = n.r16((n.r[4] as u32).wrapping_add(0x1)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.w8((n.r[5] as u32).wrapping_sub(0x3), n.r[2] as u8);
                n.w16((n.r[5] as u32).wrapping_sub(0x2), n.r[3] as u16);
                n.cycles = cyc; n.pc = 0x802E2418; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2418(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2418 => {
                cyc += 3;
                n.r[1] = if (n.r[6] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[1] = if (n.r[6] as i64) < (16i64) { 1 } else { 0 };
                    cur_pc = 0x802E2478;
                } else {
                    cur_pc = 0x802E2424;
                }
            }
            0x802E2424 => {
                cyc += 20;
                n.r[2] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[4] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[4] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[5] as u32).wrapping_sub(0x20), n.r[2] as u32);
                n.w32((n.r[5] as u32).wrapping_sub(0x1C), n.r[3] as u32);
                n.w32((n.r[5] as u32).wrapping_sub(0x18), n.r[8] as u32);
                n.w32((n.r[5] as u32).wrapping_sub(0x14), n.r[9] as u32);
                n.w32((n.r[5] as u32).wrapping_sub(0x10), n.r[10] as u32);
                n.w32((n.r[5] as u32).wrapping_sub(0xC), n.r[11] as u32);
                n.w32((n.r[5] as u32).wrapping_sub(0x8), n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[5] as u32).wrapping_sub(0x4), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2418; return; }
                    cur_pc = 0x802E2418;
                } else {
                    cur_pc = 0x802E2474;
                }
            }
            0x802E2474 => {
                cyc += 2;
                n.r[1] = if (n.r[6] as i64) < (16i64) { 1 } else { 0 };
                cur_pc = 0x802E2478;
            }
            0x802E2478 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[1] = if (n.r[6] as i64) < (4i64) { 1 } else { 0 };
                    cur_pc = 0x802E24B4;
                } else {
                    cur_pc = 0x802E2480;
                }
            }
            0x802E2480 => {
                cyc += 12;
                n.r[2] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[5] as u32).wrapping_sub(0x10), n.r[2] as u32);
                n.w32((n.r[5] as u32).wrapping_sub(0xC), n.r[3] as u32);
                n.w32((n.r[5] as u32).wrapping_sub(0x8), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[5] as u32).wrapping_sub(0x4), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2474; return; }
                    cur_pc = 0x802E2474;
                } else {
                    cur_pc = 0x802E24B0;
                }
            }
            0x802E24B0 => {
                cyc += 2;
                n.r[1] = if (n.r[6] as i64) < (4i64) { 1 } else { 0 };
                cur_pc = 0x802E24B4;
            }
            0x802E24B4 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E238C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E24BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e24bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E24BC => {
                cyc += 6;
                n.r[2] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[5] as u32).wrapping_sub(0x4), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E24B0; return;
                } else {
                    cur_pc = 0x802E24D4;
                }
            }
            0x802E24D4 => {
                cyc += 2;
                n.r[1] = if (n.r[6] as i64) < (16i64) { 1 } else { 0 };
                cur_pc = 0x802E24D8;
            }
            0x802E24D8 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E24F4;
                } else {
                    cur_pc = 0x802E24E4;
                }
            }
            0x802E24E4 => {
                cyc += 4;
                n.r[2] = n.r[4] & 0x3u64;
                n.r[3] = n.r[5] & 0x3u64;
                let b_taken = n.r[2] == n.r[3];
                if b_taken {
                    cur_pc = 0x802E2524;
                } else {
                    cur_pc = 0x802E24F4;
                }
            }
            0x802E24F4 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E23AC; return;
                } else {
                    cur_pc = 0x802E24FC;
                }
            }
            0x802E24FC => {
                cyc += 4;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802E2508;
            }
            0x802E2508 => {
                cyc += 5;
                n.r[2] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[3];
                n.w8((n.r[5] as u32).wrapping_add(0x1), n.r[2] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2508; return; }
                    cur_pc = 0x802E2508;
                } else {
                    cur_pc = 0x802E251C;
                }
            }
            0x802E251C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[7];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2524 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2588; return;
                } else {
                    cur_pc = 0x802E252C;
                }
            }
            0x802E252C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E256C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E2534; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2534(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2534 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.r[2] = n.r16((n.r[4] as u32).wrapping_sub(0x2)) as i16 as i64 as u64;
                    cur_pc = 0x802E2558;
                } else {
                    cur_pc = 0x802E253C;
                }
            }
            0x802E253C => {
                cyc += 6;
                n.r[2] = n.r8((n.r[4] as u32).wrapping_sub(0x1)) as i8 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[5] as u32, n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x802E2588;
                } else {
                    cur_pc = 0x802E2554;
                }
            }
            0x802E2554 => {
                cyc += 2;
                n.r[2] = n.r16((n.r[4] as u32).wrapping_sub(0x2)) as i16 as i64 as u64;
                cur_pc = 0x802E2558;
            }
            0x802E2558 => {
                cyc += 5;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[5] as u32, n.r[2] as u16);
                if b_taken {
                    cur_pc = 0x802E2588;
                } else {
                    cur_pc = 0x802E256C;
                }
            }
            0x802E256C => {
                cyc += 8;
                n.r[2] = n.r8((n.r[4] as u32).wrapping_sub(0x1)) as i8 as i64 as u64;
                n.r[3] = n.r16((n.r[4] as u32).wrapping_sub(0x3)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.w8((n.r[5] as u32).wrapping_add(0x2), n.r[2] as u8);
                n.w16(n.r[5] as u32, n.r[3] as u16);
                cur_pc = 0x802E2588;
            }
            0x802E2588 => {
                cyc += 3;
                n.r[1] = if (n.r[6] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[1] = if (n.r[6] as i64) < (16i64) { 1 } else { 0 };
                    n.cycles = cyc; n.pc = 0x802E25E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E2594; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2594(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2594 => {
                cyc += 20;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[4] as u32).wrapping_sub(0xC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_sub(0x10)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[4] as u32).wrapping_sub(0x14)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[4] as u32).wrapping_sub(0x18)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[4] as u32).wrapping_sub(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[4] as u32).wrapping_sub(0x20)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[5] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x18), n.r[3] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[5] as u32, n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2588; return;
                } else {
                    cur_pc = 0x802E25E4;
                }
            }
            0x802E25E4 => {
                cyc += 2;
                n.r[1] = if (n.r[6] as i64) < (16i64) { 1 } else { 0 };
                cur_pc = 0x802E25E8;
            }
            0x802E25E8 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.r[1] = if (n.r[6] as i64) < (4i64) { 1 } else { 0 };
                    cur_pc = 0x802E2624;
                } else {
                    cur_pc = 0x802E25F0;
                }
            }
            0x802E25F0 => {
                cyc += 12;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[4] as u32).wrapping_sub(0xC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_sub(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[5] as u32).wrapping_add(0xC), n.r[2] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x8), n.r[3] as u32);
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[5] as u32, n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E25E4; return; }
                    cur_pc = 0x802E25E4;
                } else {
                    cur_pc = 0x802E2620;
                }
            }
            0x802E2620 => {
                cyc += 2;
                n.r[1] = if (n.r[6] as i64) < (4i64) { 1 } else { 0 };
                cur_pc = 0x802E2624;
            }
            0x802E2624 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E24F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E262C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e262c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E262C => {
                cyc += 6;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[5] as u32, n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2620; return;
                } else {
                    cur_pc = 0x802E2644;
                }
            }
            0x802E2644 => {
                cyc += 4;
                cur_pc = 0x802E2650;
            }
            0x802E2650 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4040000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[14] as u32).wrapping_add(0x10), n.r[4] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2660 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4040000u64;
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802E2668;
            }
            0x802E2668 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = n.r[5] & 0x1u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802E2680;
                } else {
                    cur_pc = 0x802E2678;
                }
            }
            0x802E2678 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802E268C;
                } else {
                    cur_pc = 0x802E2680;
                }
            }
            0x802E2680 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFFA4080000u64;
                n.w32(n.r[24] as u32, n.r[4] as u32);
                n.r[2] = 0u64;
                cur_pc = 0x802E268C;
            }
            0x802E268C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E26A0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF802E26BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[7] as u32);
                n.cycles = cyc; n.pc = 0x802E2730; return;
            }
            0x802E26BC => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E26CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E26C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e26c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E26C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x802E271C;
                } else {
                    cur_pc = 0x802E26CC;
                }
            }
            0x802E26CC => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFA4040000u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF802E26E0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802E26E0 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFFA4040000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802E2708;
                } else {
                    cur_pc = 0x802E26F4;
                }
            }
            0x802E26F4 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFA4040000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0xC), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802E2718;
                } else {
                    cur_pc = 0x802E2708;
                }
            }
            0x802E2708 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFA4040000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x8), n.r[12] as u32);
                cur_pc = 0x802E2718;
            }
            0x802E2718 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802E271C;
            }
            0x802E271C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2730 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4040000u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802E2738;
            }
            0x802E2738 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = n.r[4] & 0x1Cu64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2750; return;
                } else {
                    cur_pc = 0x802E2748;
                }
            }
            0x802E2748 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2754; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E2750; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2750(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2750 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802E2754;
            }
            0x802E2754 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2760 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF802E2774u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.cycles = cyc; n.pc = 0x802E28D0; return;
            }
            0x802E2774 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802E2784;
                } else {
                    cur_pc = 0x802E277C;
                }
            }
            0x802E277C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E27FC; return;
                } else {
                    cur_pc = 0x802E2784;
                }
            }
            0x802E2784 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E27A0;
                } else {
                    cur_pc = 0x802E2794;
                }
            }
            0x802E2794 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E27A0u64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x802E27A0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E27A8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x802E27A8 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFFA4800000u64;
                n.w32(n.r[15] as u32, n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E27D0; return;
                } else {
                    cur_pc = 0x802E27BC;
                }
            }
            0x802E27BC => {
                cyc += 5;
                n.r[25] = 0x1FC00000u64;
                n.r[25] = n.r[25] | 0x7C0u64;
                n.r[8] = 0xFFFFFFFFA4800000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E27E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E27D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e27d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E27D0 => {
                cyc += 5;
                n.r[9] = 0x1FC00000u64;
                n.r[9] = n.r[9] | 0x7C0u64;
                n.r[10] = 0xFFFFFFFFA4800000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x10), n.r[9] as u32);
                cur_pc = 0x802E27E0;
            }
            0x802E27E0 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x802E27F8;
                } else {
                    cur_pc = 0x802E27EC;
                }
            }
            0x802E27EC => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E27F8u64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            0x802E27F8 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802E27FC;
            }
            0x802E27FC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2810 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B20), n.r[14] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFF330)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF338)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E283Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x802E283C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF338)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802E2850u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802E2850 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2860 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7B20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2868; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2868(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2868 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802E2880;
                } else {
                    cur_pc = 0x802E2878;
                }
            }
            0x802E2878 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E2880u64;
                n.cycles = cyc; n.pc = 0x802E2810; return;
            }
            0x802E2880 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF338)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E2894u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802E2894 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E28A4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF338)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802E28C0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x802E28C0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E28D0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFFA4800000u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                cur_pc = 0x802E28D8;
            }
            0x802E28D8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = n.r[4] & 0x3u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802E28F0;
                } else {
                    cur_pc = 0x802E28E8;
                }
            }
            0x802E28E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E28F4; return;
                } else {
                    cur_pc = 0x802E28F0;
                }
            }
            0x802E28F0 => {
                cyc += 2;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = 0x802E28F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e28f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E28F4 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2900 => {
                cyc += 12;
                n.r[14] = ((n.r[4] as u32) >> 24) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32) >> 16) as i32 as i64 as u64;
                n.r[8] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFu64;
                n.r[25] = n.r[24] & 0xFFu64;
                n.r[9] = n.r[8] & 0xFFu64;
                n.r[10] = n.r[4] & 0xFFu64;
                n.w8(n.r[5] as u32, n.r[15] as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x1), n.r[25] as u8);
                n.w8((n.r[5] as u32).wrapping_add(0x2), n.r[9] as u8);
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[5] as u32).wrapping_add(0x3), n.r[10] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2930 => {
                cyc += 2;
                n.r[14] = n.r8(n.r[4] as u32) as u64;
                cur_pc = 0x802E2934;
            }
            0x802E2934 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFu64;
                n.r[24] = ((n.r[15] as u32) << 24) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[25] = n.r8((n.r[4] as u32).wrapping_add(0x1)) as u64;
                n.r[8] = n.r[25] & 0xFFu64;
                n.r[9] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = n.r[24] | n.r[9];
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r8((n.r[4] as u32).wrapping_add(0x2)) as u64;
                n.r[12] = n.r[11] & 0xFFu64;
                n.r[13] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = n.r[10] | n.r[13];
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r8((n.r[4] as u32).wrapping_add(0x3)) as u64;
                n.r[25] = n.r[15] & 0xFFu64;
                n.r[8] = n.r[14] | n.r[25];
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[8];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2988(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2988 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x1C)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFF3Fu64;
                n.r[24] = n.r[15] | 0x80u64;
                n.r[10] = n.r[24] & 0xFFu64;
                n.r[8] = n.r[25] & 0x3u64;
                n.r[9] = n.r[8] & 0x3u64;
                n.r[11] = n.r[10] & 0xFFFCu64;
                n.w8((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u8);
                n.r[12] = n.r[9] | n.r[11];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u8);
                let b_taken = (n.r[25] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                if b_taken {
                    cur_pc = 0x802E29FC;
                } else {
                    cur_pc = 0x802E29CC;
                }
            }
            0x802E29CC => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[15] as u32) as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x1D), n.r[8] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E29CC; return; }
                    cur_pc = 0x802E29CC;
                } else {
                    cur_pc = 0x802E29FC;
                }
            }
            0x802E29FC => {
                cyc += 5;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFC0000000u64;
                n.r[31] = 0xFFFFFFFF802E2A10u64;
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802E51F0; return;
            }
            0x802E2A10 => {
                cyc += 3;
                n.r[15] = n.r[2] & 0x2000u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2A30; return;
                } else {
                    cur_pc = 0x802E2A1C;
                }
            }
            0x802E2A1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E2A24u64;
                n.cycles = cyc; n.pc = 0x802E51F0; return;
            }
            0x802E2A24 => {
                cyc += 3;
                n.r[8] = n.r[2] & 0x2000u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2A1C; return; }
                    cur_pc = 0x802E2A1C;
                } else {
                    n.cycles = cyc; n.pc = 0x802E2A30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2a30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2A30 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFFC0000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0xC), 0u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2A48 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7B44)) as i32 as i64 as u64;
                cur_pc = 0x802E2A50;
            }
            0x802E2A50 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                if b_taken {
                    cur_pc = 0x802E2AA0;
                } else {
                    cur_pc = 0x802E2A64;
                }
            }
            0x802E2A64 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E2A6Cu64;
                n.cycles = cyc; n.pc = 0x802E51F0; return;
            }
            0x802E2A6C => {
                cyc += 3;
                n.r[15] = n.r[2] & 0x2000u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802E2A8C;
                } else {
                    cur_pc = 0x802E2A78;
                }
            }
            0x802E2A78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E2A80u64;
                n.cycles = cyc; n.pc = 0x802E51F0; return;
            }
            0x802E2A80 => {
                cyc += 3;
                n.r[24] = n.r[2] & 0x2000u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2A78; return; }
                    cur_pc = 0x802E2A78;
                } else {
                    cur_pc = 0x802E2A8C;
                }
            }
            0x802E2A8C => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFFC0000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), 0u32);
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B44), n.r[8] as u32);
                cur_pc = 0x802E2AA0;
            }
            0x802E2AA0 => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.div(n.r[9] as i32, n.r[1] as i32);
                n.r[10] = n.hi;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                let b_taken = (n.r[11] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2AF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E2AC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2ac4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2AC4 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802E2AD8u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2988; return;
            }
            0x802E2AD8 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2AC4; return; }
                    cur_pc = 0x802E2AC4;
                } else {
                    cur_pc = 0x802E2AF0;
                }
            }
            0x802E2AF0 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802E2B10;
                } else {
                    cur_pc = 0x802E2AFC;
                }
            }
            0x802E2AFC => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = n.r[25];
                n.r[31] = 0xFFFFFFFF802E2B10u64;
                n.r[4] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2988; return;
            }
            0x802E2B10 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2B20 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF350)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E2B38u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2930; return;
            }
            0x802E2B38 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF350)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[31] = 0xFFFFFFFF802E2B4Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2930; return;
            }
            0x802E2B4C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[2] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E2B5Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E2A48; return;
            }
            0x802E2B5C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2b6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2B6C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF450)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E2B88u64;
                n.r[5] = 0x190u64;
                n.cycles = cyc; n.pc = 0x802E2A48; return;
            }
            0x802E2B88 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2B98 => {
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
                    n.cycles = cyc; n.pc = 0x802E2C18; return;
                } else {
                    cur_pc = 0x802E2BC8;
                }
            }
            0x802E2BC8 => {
                cyc += 20;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7B34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x29)) as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7B34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xCB0), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B34), n.r[12] as u32);
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x3u64;
                n.r[1] = if n.r[14] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2BC8; return; }
                    cur_pc = 0x802E2BC8;
                } else {
                    n.cycles = cyc; n.pc = 0x802E2C18; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2c18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2C18 => {
                cyc += 10;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7B38)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF80300000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_add(0x7B30)) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0x3u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B38), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x802E2C54;
                } else {
                    cur_pc = 0x802E2C40;
                }
            }
            0x802E2C40 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2CE0; return;
                } else {
                    cur_pc = 0x802E2C4C;
                }
            }
            0x802E2C4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2D48; return;
                } else {
                    cur_pc = 0x802E2C54;
                }
            }
            0x802E2C54 => {
                cyc += 5;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[11] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x802E2C78;
                } else {
                    cur_pc = 0x802E2C68;
                }
            }
            0x802E2C68 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x802E2CA0;
                } else {
                    cur_pc = 0x802E2C70;
                }
            }
            0x802E2C70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2CC4; return;
                } else {
                    cur_pc = 0x802E2C78;
                }
            }
            0x802E2C78 => {
                cyc += 10;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B30), n.r[12] as u32);
                n.r[14] = 0x9u64;
                n.r[15] = n.r[13] & 0x3u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B38), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2D60; return;
                } else {
                    cur_pc = 0x802E2CA0;
                }
            }
            0x802E2CA0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E2CA8u64;
                n.cycles = cyc; n.pc = 0x802E2B6C; return;
            }
            0x802E2CA8 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B30), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B34), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B38), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2D60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E2CC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2cc4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2CC4 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B30), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B34), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B38), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2D60; return;
                } else {
                    cur_pc = 0x802E2CE0;
                }
            }
            0x802E2CE0 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7B38)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2D60; return;
                } else {
                    cur_pc = 0x802E2CF0;
                }
            }
            0x802E2CF0 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80400000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFF350)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[25] as u32) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E2D2C;
                } else {
                    cur_pc = 0x802E2D08;
                }
            }
            0x802E2D08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E2D10u64;
                n.cycles = cyc; n.pc = 0x802E2B20; return;
            }
            0x802E2D10 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B30), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B34), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B38), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2D60; return;
                } else {
                    cur_pc = 0x802E2D2C;
                }
            }
            0x802E2D2C => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B30), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B34), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B38), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2D60; return;
                } else {
                    cur_pc = 0x802E2D48;
                }
            }
            0x802E2D48 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B30), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B34), 0u32);
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B38), 0u32);
                n.cycles = cyc; n.pc = 0x802E2D60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2d60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2D60 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2D80 => {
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
                    cur_pc = 0x802E2E08;
                } else {
                    cur_pc = 0x802E2DD8;
                }
            }
            0x802E2DD8 => {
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
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2DD8; return; }
                    cur_pc = 0x802E2DD8;
                } else {
                    cur_pc = 0x802E2E08;
                }
            }
            0x802E2E08 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[31] = 0xFFFFFFFF802E2E14u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7B44)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E5200; return;
            }
            0x802E2E14 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2E30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E2E1C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2e1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2E1C => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[31] = 0xFFFFFFFF802E2E28u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7B44)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E5200; return;
            }
            0x802E2E28 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2E1C; return; }
                    cur_pc = 0x802E2E1C;
                } else {
                    cur_pc = 0x802E2E30;
                }
            }
            0x802E2E30 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E2E38u64;
                n.cycles = cyc; n.pc = 0x802DC330; return;
            }
            0x802E2E38 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFC0000000u64;
                n.r[31] = 0xFFFFFFFF802E2E50u64;
                n.w32(n.r[8] as u32, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802E51F0; return;
            }
            0x802E2E50 => {
                cyc += 3;
                n.r[9] = n.r[2] & 0x2000u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802E2E70;
                } else {
                    cur_pc = 0x802E2E5C;
                }
            }
            0x802E2E5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802E2E64u64;
                n.cycles = cyc; n.pc = 0x802E51F0; return;
            }
            0x802E2E64 => {
                cyc += 3;
                n.r[12] = n.r[2] & 0x2000u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E2E5C; return; }
                    cur_pc = 0x802E2E5C;
                } else {
                    cur_pc = 0x802E2E70;
                }
            }
            0x802E2E70 => {
                cyc += 9;
                n.r[25] = 0xFFFFFFFFC0000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0xC), 0u32);
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7B44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E2E94u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B44), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802DC350; return;
            }
            0x802E2E94 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E2EB0 => {
                cyc += 3;
                n.cop0_w32(11, n.r[4] as u32, cyc);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2ec0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2EC0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[5] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                n.r[1] = 0x58u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[4] as u32);
                let b_taken = n.r[14] != n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                if b_taken {
                    cur_pc = 0x802E2EF0;
                } else {
                    cur_pc = 0x802E2EE0;
                }
            }
            0x802E2EE0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7B64)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802E2EFC;
                } else {
                    cur_pc = 0x802E2EF0;
                }
            }
            0x802E2EF0 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[24] as u32);
                cur_pc = 0x802E2EFC;
            }
            0x802E2EFC => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                n.r[1] = 0x6Fu64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E2F18;
                } else {
                    cur_pc = 0x802E2F0C;
                }
            }
            0x802E2F0C => {
                cyc += 3;
                n.r[8] = 0x8u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2F40; return;
                } else {
                    cur_pc = 0x802E2F18;
                }
            }
            0x802E2F18 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                n.r[1] = 0x78u64;
                let b_taken = n.r[9] == n.r[1];
                n.r[1] = 0x58u64;
                if b_taken {
                    cur_pc = 0x802E2F38;
                } else {
                    cur_pc = 0x802E2F28;
                }
            }
            0x802E2F28 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x802E2F38;
                } else {
                    cur_pc = 0x802E2F30;
                }
            }
            0x802E2F30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0xAu64;
                if b_taken {
                    cur_pc = 0x802E2F3C;
                } else {
                    cur_pc = 0x802E2F38;
                }
            }
            0x802E2F38 => {
                cyc += 2;
                n.r[16] = 0x10u64;
                cur_pc = 0x802E2F3C;
            }
            0x802E2F3C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x802E2F40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2f40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2F40 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = 0x18u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[1] = 0x64u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                let b_taken = n.r[14] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x802E2F74;
                } else {
                    cur_pc = 0x802E2F68;
                }
            }
            0x802E2F68 => {
                cyc += 3;
                n.r[1] = 0x69u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E2FB8;
                } else {
                    cur_pc = 0x802E2F74;
                }
            }
            0x802E2F74 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802E2FB8;
                } else {
                    cur_pc = 0x802E2F88;
                }
            }
            0x802E2F88 => {
                cyc += 2;
                let b_taken = (n.r[24] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802E2F98;
                } else {
                    cur_pc = 0x802E2F90;
                }
            }
            0x802E2F90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802E2FB8;
                } else {
                    cur_pc = 0x802E2F98;
                }
            }
            0x802E2F98 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = !(n.r[8] | 0u64);
                n.r[1] = if n.r[9] < 0x1u64 { 1 } else { 0 };
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[11] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[10] as u32);
                cur_pc = 0x802E2FB8;
            }
            0x802E2FB8 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2FE0; return;
                } else {
                    cur_pc = 0x802E2FC8;
                }
            }
            0x802E2FC8 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E2FE0; return;
                } else {
                    cur_pc = 0x802E2FD0;
                }
            }
            0x802E2FD0 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E301C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E2FE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e2fe0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E2FE0 => {
                cyc += 9;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[16] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[7] = n.r[24];
                n.r[31] = 0xFFFFFFFF802E3004u64;
                n.r[6] = ((n.r[24] as i32) >> 31) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4B7C; return;
            }
            0x802E3004 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = n.r[3];
                n.r[11] = ((n.r[29] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x58), n.r[10] as u8);
                cur_pc = 0x802E301C;
            }
            0x802E301C => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[7] = n.r[12];
                n.r[31] = 0xFFFFFFFF802E3034u64;
                n.r[6] = ((n.r[12] as i32) >> 31) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x802E3034 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[2] as u32);
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[3] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3108; return;
                } else {
                    cur_pc = 0x802E3054;
                }
            }
            0x802E3054 => {
                cyc += 2;
                let b_taken = (n.r[24] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802E3064;
                } else {
                    cur_pc = 0x802E305C;
                }
            }
            0x802E305C => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3108; return;
                } else {
                    cur_pc = 0x802E3064;
                }
            }
            0x802E3064 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3108; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E3070; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3070(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3070 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = n.r[9];
                n.r[10] = ((n.r[9] as i32) >> 31) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF802E3098u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802E5260; return;
            }
            0x802E3098 => {
                cyc += 21;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = n.r[25];
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[16] as u32);
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x58), n.r[10] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3108; return;
                } else {
                    cur_pc = 0x802E30EC;
                }
            }
            0x802E30EC => {
                cyc += 2;
                let b_taken = (n.r[14] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802E30FC;
                } else {
                    cur_pc = 0x802E30F4;
                }
            }
            0x802E30F4 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3108; return;
                } else {
                    cur_pc = 0x802E30FC;
                }
            }
            0x802E30FC => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) > 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E3070; return; }
                    cur_pc = 0x802E3070;
                } else {
                    n.cycles = cyc; n.pc = 0x802E3108; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3108(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3108 => {
                cyc += 12;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = 0x18u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E3138u64;
                n.r[5] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD40; return;
            }
            0x802E3138 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[14] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802E3158;
                } else {
                    cur_pc = 0x802E3150;
                }
            }
            0x802E3150 => {
                cyc += 3;
                n.r[25] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x10), n.r[25] as u32);
                cur_pc = 0x802E3158;
            }
            0x802E3158 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[24] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E31AC; return;
                } else {
                    cur_pc = 0x802E3168;
                }
            }
            0x802E3168 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[24] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x10u64;
                n.r[11] = n.r[9] & 0x14u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E31AC; return;
                } else {
                    cur_pc = 0x802E317C;
                }
            }
            0x802E317C => {
                cyc += 9;
                n.r[12] = n.r32((n.r[24] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[24] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E31AC; return;
                } else {
                    cur_pc = 0x802E31A0;
                }
            }
            0x802E31A0 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802E31AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e31ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E31AC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E31C0 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.fpu_ldc1(4, n.r[15] as u32);
                n.fpu_sdc1(4, (n.r[29] as u32).wrapping_add(0x68));
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802E3204;
                } else {
                    cur_pc = 0x802E31F8;
                }
            }
            0x802E31F8 => {
                cyc += 3;
                n.r[25] = 0x6u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x24), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802E3238;
                } else {
                    cur_pc = 0x802E3204;
                }
            }
            0x802E3204 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802E3238;
                } else {
                    cur_pc = 0x802E3214;
                }
            }
            0x802E3214 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[1] = 0x67u64;
                let b_taken = n.r[10] == n.r[1];
                n.r[1] = 0x47u64;
                if b_taken {
                    cur_pc = 0x802E322C;
                } else {
                    cur_pc = 0x802E3224;
                }
            }
            0x802E3224 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E3238;
                } else {
                    cur_pc = 0x802E322C;
                }
            }
            0x802E322C => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                n.w32((n.r[12] as u32).wrapping_add(0x24), n.r[11] as u32);
                cur_pc = 0x802E3238;
            }
            0x802E3238 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x62)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E3244u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E37C0; return;
            }
            0x802E3244 => {
                cyc += 4;
                n.w16((n.r[29] as u32).wrapping_add(0x66), n.r[2] as u16);
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x66)) as i16 as i64 as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3298; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E3254; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3254(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3254 => {
                cyc += 2;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E3268;
                } else {
                    cur_pc = 0x802E325C;
                }
            }
            0x802E325C => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80310000u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFE338)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E3270;
                } else {
                    cur_pc = 0x802E3268;
                }
            }
            0x802E3268 => {
                cyc += 3;
                n.r[16] = 0xFFFFFFFF80310000u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFE33C)) as i32 as i64 as u64;
                cur_pc = 0x802E3270;
            }
            0x802E3270 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[24] = 0x3u64;
                n.r[5] = n.r[16];
                n.w32((n.r[14] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E3290u64;
                n.r[6] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD40; return;
            }
            0x802E3290 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E37AC; return;
                } else {
                    cur_pc = 0x802E3298;
                }
            }
            0x802E3298 => {
                cyc += 3;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x66)) as i16 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802E32B0;
                } else {
                    cur_pc = 0x802E32A4;
                }
            }
            0x802E32A4 => {
                cyc += 3;
                n.w16((n.r[29] as u32).wrapping_add(0x64), 0u64 as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x62), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3790; return;
                } else {
                    cur_pc = 0x802E32B0;
                }
            }
            0x802E32B0 => {
                cyc += 8;
                n.fpu_ldc1(6, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_mtc1(9, 0u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(60, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E32D8; return;
                } else {
                    cur_pc = 0x802E32D0;
                }
            }
            0x802E32D0 => {
                cyc += 3;
                n.fpu_d(7, 10, 6, 0);
                n.fpu_sdc1(10, (n.r[29] as u32).wrapping_add(0x68));
                n.cycles = cyc; n.pc = 0x802E32D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e32d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E32D8 => {
                cyc += 15;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[1] = 0x7597u64;
                n.multu(n.r[8] as u32, n.r[1] as u32);
                n.r[1] = 0x10000u64;
                n.r[1] = n.r[1] | 0x86A0u64;
                n.r[9] = n.lo;
                n.div(n.r[9] as i32, n.r[1] as i32);
                n.r[10] = n.lo;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3398; return;
                } else {
                    cur_pc = 0x802E3314;
                }
            }
            0x802E3314 => {
                cyc += 12;
                n.r[14] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.r[24] = 0x3u64;
                n.r[15] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[8] = n.r[15] & n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[9] as u16);
                let b_taken = (n.r[10] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E342C; return;
                } else {
                    cur_pc = 0x802E3344;
                }
            }
            0x802E3344 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0x1u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3374; return;
                } else {
                    cur_pc = 0x802E3354;
                }
            }
            0x802E3354 => {
                cyc += 9;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(16, (n.r[29] as u32).wrapping_add(0x68));
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x1D10));
                n.fpu_d(2, 4, 16, 18);
                n.fpu_sdc1(4, (n.r[29] as u32).wrapping_add(0x68));
                n.cycles = cyc; n.pc = 0x802E3374; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3374(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3374 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as i32) >> 1) as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[8] as u32);
                let b_taken = (n.r[25] as i64) > 0;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3344; return;
                } else {
                    cur_pc = 0x802E3390;
                }
            }
            0x802E3390 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E342C; return;
                } else {
                    cur_pc = 0x802E3398;
                }
            }
            0x802E3398 => {
                cyc += 3;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                n.r[1] = 0x3FF00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E342C; return;
                } else {
                    cur_pc = 0x802E33A4;
                }
            }
            0x802E33A4 => {
                cyc += 11;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFFFFFFFFCu64;
                n.r[10] = n.r[9] & n.r[1];
                n.fpu_mtc1(8, 0u32);
                n.r[12] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 16) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[10] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), 0u32);
                let b_taken = (n.r[13] as i64) <= 0;
                n.fpu_sdc1(8, (n.r[29] as u32).wrapping_add(0x50));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E341C; return;
                } else {
                    cur_pc = 0x802E33D0;
                }
            }
            0x802E33D0 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = n.r[11] & 0x1u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802E3400;
                } else {
                    cur_pc = 0x802E33E0;
                }
            }
            0x802E33E0 => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[29] as u32).wrapping_add(0x50));
                n.r[15] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x1D10));
                n.fpu_d(2, 16, 6, 10);
                n.fpu_sdc1(16, (n.r[29] as u32).wrapping_add(0x50));
                cur_pc = 0x802E3400;
            }
            0x802E3400 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as i32) >> 1) as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[10] as u32);
                let b_taken = (n.r[25] as i64) > 0;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E33D0; return; }
                    cur_pc = 0x802E33D0;
                } else {
                    n.cycles = cyc; n.pc = 0x802E341C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e341c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E341C => {
                cyc += 5;
                n.fpu_ldc1(18, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_ldc1(4, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_d(3, 8, 18, 4);
                n.fpu_sdc1(8, (n.r[29] as u32).wrapping_add(0x68));
                cur_pc = 0x802E342C;
            }
            0x802E342C => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[1] = 0x66u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E3448;
                } else {
                    cur_pc = 0x802E343C;
                }
            }
            0x802E343C => {
                cyc += 3;
                n.r[16] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E344C;
                } else {
                    cur_pc = 0x802E3448;
                }
            }
            0x802E3448 => {
                cyc += 2;
                n.r[16] = 0x6u64;
                cur_pc = 0x802E344C;
            }
            0x802E344C => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[13] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[16] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802E3474;
                } else {
                    cur_pc = 0x802E346C;
                }
            }
            0x802E346C => {
                cyc += 3;
                n.r[15] = 0x13u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[15] as u32);
                cur_pc = 0x802E3474;
            }
            0x802E3474 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = 0x30u64;
                n.w8(n.r[9] as u32, n.r[8] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E35C0; return;
                } else {
                    cur_pc = 0x802E3494;
                }
            }
            0x802E3494 => {
                cyc += 7;
                n.fpu_mtc1(7, 0u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_ldc1(10, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_d(60, 0, 6, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E35C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E34B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e34b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E34B0 => {
                cyc += 8;
                n.fpu_ldc1(16, (n.r[29] as u32).wrapping_add(0x68));
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.fpu_d(13, 18, 16, 0);
                n.r[24] = ((n.r[14] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[11] = n.fpu_mfc1(18);
                let b_taken = (n.r[24] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x802E34EC;
                } else {
                    cur_pc = 0x802E34D0;
                }
            }
            0x802E34D0 => {
                cyc += 8;
                n.fpu_mtc1(4, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x1CB8));
                n.fpu_w(33, 8, 4);
                n.fpu_d(1, 6, 16, 8);
                n.fpu_d(2, 18, 6, 10);
                n.fpu_sdc1(18, (n.r[29] as u32).wrapping_add(0x68));
                cur_pc = 0x802E34EC;
            }
            0x802E34EC => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = 0x8u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                let b_taken = (n.r[10] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E355C; return;
                } else {
                    cur_pc = 0x802E3508;
                }
            }
            0x802E3508 => {
                cyc += 3;
                n.r[25] = 0x7u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[25] as u32);
                cur_pc = 0x802E3510;
            }
            0x802E3510 => {
                cyc += 4;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E3520u64;
                n.r[6] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802E5360; return;
            }
            0x802E3520 => {
                cyc += 11;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[13] as u32);
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[24] as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E355C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E354C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e354c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E354C => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3510; return;
                } else {
                    cur_pc = 0x802E355C;
                }
            }
            0x802E355C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) < 0;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x802E3590;
                } else {
                    cur_pc = 0x802E356C;
                }
            }
            0x802E356C => {
                cyc += 9;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = 0x30u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.w8(n.r[14] as u32, n.r[24] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E356C; return; }
                    cur_pc = 0x802E356C;
                } else {
                    cur_pc = 0x802E3590;
                }
            }
            0x802E3590 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x802E35C0;
                } else {
                    cur_pc = 0x802E35A4;
                }
            }
            0x802E35A4 => {
                cyc += 7;
                n.fpu_mtc1(5, 0u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_ldc1(16, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_d(60, 0, 4, 16);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E34B0; return;
                } else {
                    cur_pc = 0x802E35C0;
                }
            }
            0x802E35C0 => {
                cyc += 14;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x7)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[11] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.r[15] = n.r8((n.r[25] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = 0x30u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E362C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E35F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e35f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E35F8 => {
                cyc += 13;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[12] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[9] as u32);
                n.r[13] = n.r8(n.r[14] as u32) as u64;
                n.r[1] = 0x30u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E35F8; return; }
                    cur_pc = 0x802E35F8;
                } else {
                    cur_pc = 0x802E362C;
                }
            }
            0x802E362C => {
                cyc += 4;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[1] = 0x66u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E3648;
                } else {
                    cur_pc = 0x802E363C;
                }
            }
            0x802E363C => {
                cyc += 3;
                n.r[16] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802E3670;
                } else {
                    cur_pc = 0x802E3648;
                }
            }
            0x802E3648 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[1] = 0x65u64;
                let b_taken = n.r[25] == n.r[1];
                n.r[1] = 0x45u64;
                if b_taken {
                    cur_pc = 0x802E3660;
                } else {
                    cur_pc = 0x802E3658;
                }
            }
            0x802E3658 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E3668;
                } else {
                    cur_pc = 0x802E3660;
                }
            }
            0x802E3660 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802E366C;
                } else {
                    cur_pc = 0x802E3668;
                }
            }
            0x802E3668 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x802E366C;
            }
            0x802E366C => {
                cyc += 2;
                n.r[16] = n.r[17];
                cur_pc = 0x802E3670;
            }
            0x802E3670 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[16] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3698; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E3694; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3694(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3694 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u16);
                cur_pc = 0x802E3698;
            }
            0x802E3698 => {
                cyc += 3;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3790; return;
                } else {
                    cur_pc = 0x802E36A4;
                }
            }
            0x802E36A4 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802E36D8;
                } else {
                    cur_pc = 0x802E36B4;
                }
            }
            0x802E36B4 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[11] as u32) as u64;
                n.r[1] = if (n.r[25] as i64) < (53i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802E36D8;
                } else {
                    cur_pc = 0x802E36CC;
                }
            }
            0x802E36CC => {
                cyc += 3;
                n.r[15] = 0x39u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3B), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x802E36E0;
                } else {
                    cur_pc = 0x802E36D8;
                }
            }
            0x802E36D8 => {
                cyc += 3;
                n.r[8] = 0x30u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3B), n.r[8] as u8);
                cur_pc = 0x802E36E0;
            }
            0x802E36E0 => {
                cyc += 10;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[14] as u32) as u64;
                let b_taken = n.r[24] != n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3738; return;
                } else {
                    cur_pc = 0x802E3708;
                }
            }
            0x802E3708 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u16);
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[12] as u32) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[10] == n.r[14];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E3708; return; }
                    cur_pc = 0x802E3708;
                } else {
                    n.cycles = cyc; n.pc = 0x802E3738; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3738(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3738 => {
                cyc += 4;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[1] = 0x39u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E3760;
                } else {
                    cur_pc = 0x802E3748;
                }
            }
            0x802E3748 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[25] as u32) as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8(n.r[25] as u32, n.r[8] as u8);
                cur_pc = 0x802E3760;
            }
            0x802E3760 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802E3790;
                } else {
                    cur_pc = 0x802E376C;
                }
            }
            0x802E376C => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x62), n.r[11] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                cur_pc = 0x802E3790;
            }
            0x802E3790 => {
                cyc += 7;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x9F)) as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x64)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E37ACu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802E38A0; return;
            }
            0x802E37AC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e37c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E37C0 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0x7FFu64;
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                n.r[24] = n.r[15] & 0x7FF0u64;
                n.r[25] = ((n.r[24] as i32) >> 4) as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as i32) >> 16) as i64 as u64;
                let b_taken = n.r[9] != n.r[1];
                n.w16((n.r[29] as u32).wrapping_add(0xA), n.r[25] as u16);
                if b_taken {
                    cur_pc = 0x802E3844;
                } else {
                    cur_pc = 0x802E37EC;
                }
            }
            0x802E37EC => {
                cyc += 6;
                n.w16(n.r[4] as u32, 0u64 as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[10] as u32) as u64;
                n.r[12] = n.r[11] & 0xFu64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802E3828;
                } else {
                    cur_pc = 0x802E3804;
                }
            }
            0x802E3804 => {
                cyc += 3;
                n.r[13] = n.r16((n.r[10] as u32).wrapping_add(0x2)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802E3828;
                } else {
                    cur_pc = 0x802E3810;
                }
            }
            0x802E3810 => {
                cyc += 3;
                n.r[14] = n.r16((n.r[10] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802E3828;
                } else {
                    cur_pc = 0x802E381C;
                }
            }
            0x802E381C => {
                cyc += 3;
                n.r[15] = n.r16((n.r[10] as u32).wrapping_add(0x6)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802E3830;
                } else {
                    cur_pc = 0x802E3828;
                }
            }
            0x802E3828 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[6] = 0x2u64;
                if b_taken {
                    cur_pc = 0x802E3834;
                } else {
                    cur_pc = 0x802E3830;
                }
            }
            0x802E3830 => {
                cyc += 2;
                n.r[6] = 0x1u64;
                cur_pc = 0x802E3834;
            }
            0x802E3834 => {
                cyc += 4;
                n.r[2] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[2] as i32) >> 16) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3898; return;
                } else {
                    cur_pc = 0x802E3844;
                }
            }
            0x802E3844 => {
                cyc += 3;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E387C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E3850; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3850(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3850 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFF800Fu64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[9] = n.r16(n.r[8] as u32) as u64;
                n.r[11] = n.r[9] & n.r[1];
                n.r[12] = n.r[11] | 0x3FF0u64;
                n.w16(n.r[8] as u32, n.r[12] as u16);
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xFFFFFC02)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[4] as u32, n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x802E3898;
                } else {
                    cur_pc = 0x802E387C;
                }
            }
            0x802E387C => {
                cyc += 3;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802E3890;
                } else {
                    cur_pc = 0x802E3888;
                }
            }
            0x802E3888 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    cur_pc = 0x802E3898;
                } else {
                    cur_pc = 0x802E3890;
                }
            }
            0x802E3890 => {
                cyc += 3;
                n.w16(n.r[4] as u32, 0u64 as u16);
                n.r[2] = 0u64;
                cur_pc = 0x802E3898;
            }
            0x802E3898 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E38A0 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[14] = 0x2Eu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                let b_taken = (n.r[15] as i64) > 0;
                n.w8((n.r[29] as u32).wrapping_add(0x2F), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x802E38E0;
                } else {
                    cur_pc = 0x802E38CC;
                }
            }
            0x802E38CC => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFE340)) as i32 as i64 as u64;
                n.r[24] = 0x1u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[24] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                cur_pc = 0x802E38E0;
            }
            0x802E38E0 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[1] = 0x66u64;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x67u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3924; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E38F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e38f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E38F0 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[1];
                n.r[1] = 0x47u64;
                if b_taken {
                    cur_pc = 0x802E3900;
                } else {
                    cur_pc = 0x802E38F8;
                }
            }
            0x802E38F8 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3C50; return;
                } else {
                    cur_pc = 0x802E3900;
                }
            }
            0x802E3900 => {
                cyc += 4;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (-4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3C50; return;
                } else {
                    cur_pc = 0x802E3910;
                }
            }
            0x802E3910 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3C50; return;
                } else {
                    cur_pc = 0x802E3924;
                }
            }
            0x802E3924 => {
                cyc += 6;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[1] = 0x66u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[14] == n.r[1];
                n.w16((n.r[29] as u32).wrapping_add(0x42), n.r[13] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3990; return;
                } else {
                    cur_pc = 0x802E393C;
                }
            }
            0x802E393C => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0x8u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802E3968;
                } else {
                    cur_pc = 0x802E3950;
                }
            }
            0x802E3950 => {
                cyc += 5;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[15] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802E3968;
                } else {
                    cur_pc = 0x802E3964;
                }
            }
            0x802E3964 => {
                cyc += 2;
                n.w32((n.r[15] as u32).wrapping_add(0x24), n.r[8] as u32);
                cur_pc = 0x802E3968;
            }
            0x802E3968 => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[9] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3990; return;
                } else {
                    cur_pc = 0x802E398C;
                }
            }
            0x802E398C => {
                cyc += 2;
                n.w32((n.r[14] as u32).wrapping_add(0x24), 0u32);
                n.cycles = cyc; n.pc = 0x802E3990; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3990(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3990 => {
                cyc += 3;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3AAC; return;
                } else {
                    cur_pc = 0x802E399C;
                }
            }
            0x802E399C => {
                cyc += 14;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = 0x30u64;
                n.r[15] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8(n.r[12] as u32, n.r[10] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802E39E4;
                } else {
                    cur_pc = 0x802E39D4;
                }
            }
            0x802E39D4 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[14] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r[8] & 0x8u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802E3A0C;
                } else {
                    cur_pc = 0x802E39E4;
                }
            }
            0x802E39E4 => {
                cyc += 11;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8(n.r[24] as u32, n.r[11] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x14), n.r[14] as u32);
                cur_pc = 0x802E3A0C;
            }
            0x802E3A0C => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[8] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = (0u32.wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3A30; return;
                } else {
                    cur_pc = 0x802E3A28;
                }
            }
            0x802E3A28 => {
                cyc += 3;
                n.r[9] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x42), n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x802E3A30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3a30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3A30 => {
                cyc += 15;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[14] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802E3A70;
                } else {
                    cur_pc = 0x802E3A6C;
                }
            }
            0x802E3A6C => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[15] as u16);
                cur_pc = 0x802E3A70;
            }
            0x802E3A70 => {
                cyc += 9;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[16] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x1C), n.r[16] as u32);
                n.r[6] = n.r[16];
                n.r[31] = 0xFFFFFFFF802E3A94u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD40; return;
            }
            0x802E3A94 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[13] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[13] as u32).wrapping_add(0x20), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3F20; return;
                } else {
                    cur_pc = 0x802E3AAC;
                }
            }
            0x802E3AAC => {
                cyc += 5;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3B5C; return;
                } else {
                    cur_pc = 0x802E3AC0;
                }
            }
            0x802E3AC0 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = n.r[12];
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E3ADCu64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3adc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3ADC => {
                cyc += 14;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[25] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802E3B24;
                } else {
                    cur_pc = 0x802E3B14;
                }
            }
            0x802E3B14 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r[8] & 0x8u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802E3B4C;
                } else {
                    cur_pc = 0x802E3B24;
                }
            }
            0x802E3B24 => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, n.r[14] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[24] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x1C), n.r[25] as u32);
                cur_pc = 0x802E3B4C;
            }
            0x802E3B4C => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_add(0x20), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3F20; return;
                } else {
                    cur_pc = 0x802E3B5C;
                }
            }
            0x802E3B5C => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E3B78u64;
                n.r[4] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3b78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3B78 => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[8] as u16);
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802E3BBC;
                } else {
                    cur_pc = 0x802E3BAC;
                }
            }
            0x802E3BAC => {
                cyc += 4;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r[9] & 0x8u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802E3BE4;
                } else {
                    cur_pc = 0x802E3BBC;
                }
            }
            0x802E3BBC => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8(n.r[10] as u32, n.r[12] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x14), n.r[11] as u32);
                cur_pc = 0x802E3BE4;
            }
            0x802E3BE4 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[9] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3C00; return;
                } else {
                    cur_pc = 0x802E3BFC;
                }
            }
            0x802E3BFC => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[15] as u16);
                n.cycles = cyc; n.pc = 0x802E3C00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3c00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3C00 => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[5] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E3C24u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD40; return;
            }
            0x802E3C24 => {
                cyc += 11;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x18), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3F20; return;
                } else {
                    cur_pc = 0x802E3C50;
                }
            }
            0x802E3C50 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[1] = 0x67u64;
                let b_taken = n.r[10] == n.r[1];
                n.r[1] = 0x47u64;
                if b_taken {
                    cur_pc = 0x802E3C68;
                } else {
                    cur_pc = 0x802E3C60;
                }
            }
            0x802E3C60 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3CCC; return;
                } else {
                    cur_pc = 0x802E3C68;
                }
            }
            0x802E3C68 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802E3C84;
                } else {
                    cur_pc = 0x802E3C80;
                }
            }
            0x802E3C80 => {
                cyc += 2;
                n.w32((n.r[8] as u32).wrapping_add(0x24), n.r[13] as u32);
                cur_pc = 0x802E3C84;
            }
            0x802E3C84 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[25] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[24] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3CA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E3CA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3ca4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3CA4 => {
                cyc += 2;
                n.w32((n.r[24] as u32).wrapping_add(0x24), 0u32);
                cur_pc = 0x802E3CA8;
            }
            0x802E3CA8 => {
                cyc += 4;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[1] = 0x67u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x802E3CC4;
                } else {
                    cur_pc = 0x802E3CB8;
                }
            }
            0x802E3CB8 => {
                cyc += 3;
                n.r[10] = 0x65u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x802E3CCC;
                } else {
                    cur_pc = 0x802E3CC4;
                }
            }
            0x802E3CC4 => {
                cyc += 3;
                n.r[9] = 0x45u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[9] as u8);
                cur_pc = 0x802E3CCC;
            }
            0x802E3CCC => {
                cyc += 18;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[13] as u32) as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8(n.r[12] as u32, n.r[8] as u8);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[24] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3D24; return;
                } else {
                    cur_pc = 0x802E3D14;
                }
            }
            0x802E3D14 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[11] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r[25] & 0x8u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3D4C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E3D24; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3d24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3D24 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[10] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, n.r[12] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x14), n.r[11] as u32);
                cur_pc = 0x802E3D4C;
            }
            0x802E3D4C => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3DC8; return;
                } else {
                    cur_pc = 0x802E3D5C;
                }
            }
            0x802E3D5C => {
                cyc += 9;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[10] as u16);
                n.r[24] = n.r32((n.r[25] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802E3D84;
                } else {
                    cur_pc = 0x802E3D80;
                }
            }
            0x802E3D80 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x3E), n.r[24] as u16);
                cur_pc = 0x802E3D84;
            }
            0x802E3D84 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802E3DA0u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DDD40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3da0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3DA0 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x18), n.r[14] as u32);
                cur_pc = 0x802E3DC8;
            }
            0x802E3DC8 => {
                cyc += 12;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as u64;
                n.r[13] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.w8(n.r[25] as u32, n.r[10] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) < 0;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x802E3E10;
                } else {
                    cur_pc = 0x802E3DF8;
                }
            }
            0x802E3DF8 => {
                cyc += 6;
                n.r[14] = 0x2Bu64;
                n.w8(n.r[9] as u32, n.r[14] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x802E3E34;
                } else {
                    cur_pc = 0x802E3E10;
                }
            }
            0x802E3E10 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = 0x2Du64;
                n.w8(n.r[15] as u32, n.r[13] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x42), n.r[24] as u16);
                cur_pc = 0x802E3E34;
            }
            0x802E3E34 => {
                cyc += 4;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[14] as i64) < (1000i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3EB4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E3E44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3e44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3E44 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x3E8u64;
                if b_taken {
                    cur_pc = 0x802E3E7C;
                } else {
                    cur_pc = 0x802E3E4C;
                }
            }
            0x802E3E4C => {
                cyc += 13;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = n.lo;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w8(n.r[11] as u32, n.r[12] as u8);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[25] = n.hi;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x42), n.r[25] as u16);
                cur_pc = 0x802E3E7C;
            }
            0x802E3E7C => {
                cyc += 15;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[1] = 0x64u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.div(n.r[8] as i32, n.r[1] as i32);
                n.r[24] = n.lo;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, n.r[14] as u8);
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[15] = n.hi;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x42), n.r[15] as u16);
                cur_pc = 0x802E3EB4;
            }
            0x802E3EB4 => {
                cyc += 7;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[1] = 0xAu64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802E3ECC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3ecc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3ECC => {
                cyc += 13;
                n.w8(n.r[24] as u32, n.r[8] as u8);
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.div(n.r[12] as i32, n.r[1] as i32);
                n.r[11] = n.hi;
                n.r[13] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as i32) >> 16) as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x42), n.r[11] as u16);
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, n.r[10] as u8);
                cur_pc = 0x802E3EFC;
            }
            0x802E3EFC => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[8] as u32);
                n.r[12] = n.r32((n.r[24] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x1C), n.r[13] as u32);
                cur_pc = 0x802E3F20;
            }
            0x802E3F20 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x10u64;
                n.r[10] = n.r32((n.r[15] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = n.r[10] & 0x14u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3F7C; return;
                } else {
                    cur_pc = 0x802E3F38;
                }
            }
            0x802E3F38 => {
                cyc += 14;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[15] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[15] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E3F7C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802E3F70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3f70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3F70 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x10), n.r[12] as u32);
                cur_pc = 0x802E3F7C;
            }
            0x802E3F7C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E3F90 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[14] as u32);
                n.r[15] = n.r16((n.r[4] as u32).wrapping_add(0x1A)) as i16 as i64 as u64;
                n.w16((n.r[5] as u32).wrapping_add(0xC), n.r[15] as u16);
                n.r[24] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[5] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E3FAC => {
                cyc += 7;
                n.r[14] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[15] = n.r16((n.r[5] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.w16((n.r[4] as u32).wrapping_add(0x1A), n.r[15] as u16);
                n.r[24] = n.r32((n.r[5] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[4] as u32).wrapping_add(0xC), n.r[24] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E3FC8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E3FD0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802E3FD8 => {
                cyc += 7;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[3] as u32) as u64;
                n.r[14] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[14] as u32);
                n.r[15] = n.r[2] & 0x80u64;
                let b_taken = n.r[15] == 0u64;
                n.r[5] = n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802E401C; return;
                } else {
                    cur_pc = 0x802E3FF4;
                }
            }
            0x802E3FF4 => {
                cyc += 2;
                n.r[5] = n.r[2] & 0x7Fu64;
                n.cycles = cyc; n.pc = 0x802E3FF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802e3ff8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802E3FF8 => {
                cyc += 9;
                n.r[3] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[5] as u32) << 7) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[3] as u32) as u64;
                n.r[24] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[14] = n.r[2] & 0x7Fu64;
                n.r[15] = n.r[2] & 0x80u64;
                let b_taken = n.r[15] != 0u64;
                n.r[5] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802E3FF8; return; }
                    cur_pc = 0x802E3FF8;
                } else {
                    n.cycles = cyc; n.pc = 0x802E401C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

