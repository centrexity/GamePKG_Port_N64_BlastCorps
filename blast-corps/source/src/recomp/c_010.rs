// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801FAF9C {
            if v_pc < 0x801FA7F0 {
                if v_pc < 0x801FA42C {
                    if v_pc < 0x801FA1D8 {
                        if v_pc >= 0x801FA00C && v_pc <= 0x801FA094 { f_801fa00c(n); }
                        else                         if v_pc >= 0x801FA0A8 && v_pc <= 0x801FA120 { f_801fa0a8(n); }
                        else                         if v_pc >= 0x801FA134 && v_pc <= 0x801FA180 { f_801fa134(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FA1D8 && v_pc <= 0x801FA270 { f_801fa1d8(n); }
                        else                         if v_pc >= 0x801FA278 && v_pc <= 0x801FA300 { f_801fa278(n); }
                        else                         if v_pc >= 0x801FA318 && v_pc <= 0x801FA368 { f_801fa318(n); }
                        else                         if v_pc >= 0x801FA3B0 && v_pc <= 0x801FA3F4 { f_801fa3b0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FA5C8 {
                        if v_pc >= 0x801FA42C && v_pc <= 0x801FA4C8 { f_801fa42c(n); }
                        else                         if v_pc >= 0x801FA4D4 && v_pc <= 0x801FA538 { f_801fa4d4(n); }
                        else                         if v_pc >= 0x801FA53C && v_pc <= 0x801FA5B0 { f_801fa53c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FA5C8 && v_pc <= 0x801FA64C { f_801fa5c8(n); }
                        else                         if v_pc >= 0x801FA66C && v_pc <= 0x801FA6DC { f_801fa66c(n); }
                        else                         if v_pc >= 0x801FA700 && v_pc <= 0x801FA738 { f_801fa700(n); }
                        else                         if v_pc >= 0x801FA74C && v_pc <= 0x801FA7D8 { f_801fa74c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801FABFC {
                    if v_pc < 0x801FA97C {
                        if v_pc >= 0x801FA7F0 && v_pc <= 0x801FA84C { f_801fa7f0(n); }
                        else                         if v_pc >= 0x801FA864 && v_pc <= 0x801FA90C { f_801fa864(n); }
                        else                         if v_pc >= 0x801FA914 && v_pc <= 0x801FA974 { f_801fa914(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FA97C && v_pc <= 0x801FAA24 { f_801fa97c(n); }
                        else                         if v_pc >= 0x801FAA2C && v_pc <= 0x801FAAC0 { f_801faa2c(n); }
                        else                         if v_pc >= 0x801FAAC8 && v_pc <= 0x801FAB44 { f_801faac8(n); }
                        else                         if v_pc >= 0x801FAB5C && v_pc <= 0x801FABDC { f_801fab5c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FADB8 {
                        if v_pc >= 0x801FABFC && v_pc <= 0x801FAC84 { f_801fabfc(n); }
                        else                         if v_pc >= 0x801FAC94 && v_pc <= 0x801FAD08 { f_801fac94(n); }
                        else                         if v_pc >= 0x801FAD18 && v_pc <= 0x801FAD98 { f_801fad18(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FADB8 && v_pc <= 0x801FAE2C { f_801fadb8(n); }
                        else                         if v_pc >= 0x801FAE44 && v_pc <= 0x801FAE94 { f_801fae44(n); }
                        else                         if v_pc >= 0x801FAE9C && v_pc <= 0x801FAF14 { f_801fae9c(n); }
                        else                         if v_pc >= 0x801FAF1C && v_pc <= 0x801FAF7C { f_801faf1c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801FB7B4 {
                if v_pc < 0x801FB394 {
                    if v_pc < 0x801FB16C {
                        if v_pc >= 0x801FAF9C && v_pc <= 0x801FB02C { f_801faf9c(n); }
                        else                         if v_pc >= 0x801FB03C && v_pc <= 0x801FB0B8 { f_801fb03c(n); }
                        else                         if v_pc >= 0x801FB0C4 && v_pc <= 0x801FB15C { f_801fb0c4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FB16C && v_pc <= 0x801FB1C4 { f_801fb16c(n); }
                        else                         if v_pc >= 0x801FB208 && v_pc <= 0x801FB25C { f_801fb208(n); }
                        else                         if v_pc >= 0x801FB268 && v_pc <= 0x801FB2E4 { f_801fb268(n); }
                        else                         if v_pc >= 0x801FB2F0 && v_pc <= 0x801FB380 { f_801fb2f0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FB574 {
                        if v_pc >= 0x801FB394 && v_pc <= 0x801FB414 { f_801fb394(n); }
                        else                         if v_pc >= 0x801FB428 && v_pc <= 0x801FB4C8 { f_801fb428(n); }
                        else                         if v_pc >= 0x801FB4D4 && v_pc <= 0x801FB560 { f_801fb4d4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FB574 && v_pc <= 0x801FB5E0 { f_801fb574(n); }
                        else                         if v_pc >= 0x801FB618 && v_pc <= 0x801FB68C { f_801fb618(n); }
                        else                         if v_pc >= 0x801FB6A8 && v_pc <= 0x801FB728 { f_801fb6a8(n); }
                        else                         if v_pc >= 0x801FB738 && v_pc <= 0x801FB7A0 { f_801fb738(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801FBBA4 {
                    if v_pc < 0x801FB954 {
                        if v_pc >= 0x801FB7B4 && v_pc <= 0x801FB83C { f_801fb7b4(n); }
                        else                         if v_pc >= 0x801FB84C && v_pc <= 0x801FB8D8 { f_801fb84c(n); }
                        else                         if v_pc >= 0x801FB8E0 && v_pc <= 0x801FB944 { f_801fb8e0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FB954 && v_pc <= 0x801FB9C4 { f_801fb954(n); }
                        else                         if v_pc >= 0x801FB9F8 && v_pc <= 0x801FBA6C { f_801fb9f8(n); }
                        else                         if v_pc >= 0x801FBA88 && v_pc <= 0x801FBB08 { f_801fba88(n); }
                        else                         if v_pc >= 0x801FBB18 && v_pc <= 0x801FBB90 { f_801fbb18(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801FBDC4 {
                        if v_pc >= 0x801FBBA4 && v_pc <= 0x801FBC2C { f_801fbba4(n); }
                        else                         if v_pc >= 0x801FBC3C && v_pc <= 0x801FBCC8 { f_801fbc3c(n); }
                        else                         if v_pc >= 0x801FBCD0 && v_pc <= 0x801FBD34 { f_801fbcd0(n); }
                        else                         if v_pc >= 0x801FBD44 && v_pc <= 0x801FBD94 { f_801fbd44(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801FBDC4 && v_pc <= 0x801FBE64 { f_801fbdc4(n); }
                        else                         if v_pc >= 0x801FBE6C && v_pc <= 0x801FBEE0 { f_801fbe6c(n); }
                        else                         if v_pc >= 0x801FBF08 && v_pc <= 0x801FBF90 { f_801fbf08(n); }
                        else                         if v_pc >= 0x801FBFA0 && v_pc <= 0x801FBFE0 { f_801fbfa0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801FA00C || nxt > 0x801FBFE0 { return; }
    }
}

pub fn f_801fa00c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA00C => {
                cyc += 8;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x54C0));
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2F0)) as i32 as i64 as u64;
                n.fpu_s(33, 18, 16, 0);
                n.r[7] = n.fpu_mfc1(18);
                n.r[6] = n.fpu_mfc1(19);
                n.r[31] = 0xFFFFFFFF801FA02Cu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801FA02C => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0xC28)) as u64;
                n.r[25] = n.r[14] & 0x100u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    cur_pc = 0x801FA060;
                } else {
                    cur_pc = 0x801FA040;
                }
            }
            0x801FA040 => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x54BC));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x358));
                n.fpu_s(33, 6, 4, 0);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_d(0, 10, 6, 8);
                n.fpu_d(32, 16, 10, 0);
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_sub(0x54BC));
                cur_pc = 0x801FA060;
            }
            0x801FA060 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC28)) as u64;
                n.r[9] = n.r[8] & 0x200u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    cur_pc = 0x801FA094;
                } else {
                    cur_pc = 0x801FA074;
                }
            }
            0x801FA074 => {
                cyc += 9;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x54BC));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_add(0x360));
                n.fpu_s(33, 4, 18, 0);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_d(1, 8, 4, 6);
                n.fpu_d(32, 10, 8, 0);
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_sub(0x54BC));
                cur_pc = 0x801FA094;
            }
            0x801FA094 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0xC28)) as u64;
                n.r[11] = n.r[10] & 0x300u64;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA0C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FA0A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa0a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA0A8 => {
                cyc += 8;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x54BC));
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x2FC)) as i32 as i64 as u64;
                n.fpu_s(33, 18, 16, 0);
                n.r[7] = n.fpu_mfc1(18);
                n.r[6] = n.fpu_mfc1(19);
                n.r[31] = 0xFFFFFFFF801FA0C8u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801FA0C8 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0xC28)) as u64;
                n.r[13] = n.r[12] & 0x10u64;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    cur_pc = 0x801FA0F4;
                } else {
                    cur_pc = 0x801FA0DC;
                }
            }
            0x801FA0DC => {
                cyc += 7;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x54B8));
                n.r[1] = 0x42C80000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(0, 8, 4, 6);
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_sub(0x54B8));
                cur_pc = 0x801FA0F4;
            }
            0x801FA0F4 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_add(0xC28)) as u64;
                n.r[24] = n.r[15] & 0x20u64;
                let b_taken = n.r[24] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    cur_pc = 0x801FA120;
                } else {
                    cur_pc = 0x801FA108;
                }
            }
            0x801FA108 => {
                cyc += 7;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x54B8));
                n.r[1] = 0x42C80000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(1, 18, 10, 16);
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_sub(0x54B8));
                cur_pc = 0x801FA120;
            }
            0x801FA120 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0xC28)) as u64;
                n.r[25] = n.r[14] & 0x30u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA154; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FA134; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa134(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA134 => {
                cyc += 8;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x54B8));
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x304)) as i32 as i64 as u64;
                n.fpu_s(33, 6, 4, 0);
                n.r[7] = n.fpu_mfc1(6);
                n.r[6] = n.fpu_mfc1(7);
                n.r[31] = 0xFFFFFFFF801FA154u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x801FA154 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as i32) >> 3) as i64 as u64;
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801FA180 => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[1] = 0x43340000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[14] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[16] as u32);
                n.w8((n.r[1] as u32).wrapping_sub(0x56F7), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[15] as u32);
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[14] as u32);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x68));
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x64), 0u32);
                n.cycles = cyc; n.pc = 0x801FA1D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa1d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA1D8 => {
                cyc += 11;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x0u64;
                n.r[9] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x56BC), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x56C0), n.r[8] as u32);
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x801FA200;
            }
            0x801FA200 => {
                cyc += 3;
                n.r[1] = if (n.r[13] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FA1D8; return; }
                    cur_pc = 0x801FA1D8;
                } else {
                    cur_pc = 0x801FA20C;
                }
            }
            0x801FA20C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), 0u32);
                cur_pc = 0x801FA210;
            }
            0x801FA210 => {
                cyc += 18;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA278; return;
                } else {
                    cur_pc = 0x801FA258;
                }
            }
            0x801FA258 => {
                cyc += 6;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[25] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA278; return;
                } else {
                    cur_pc = 0x801FA270;
                }
            }
            0x801FA270 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA27C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FA278; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa278(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA278 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801FA27C;
            }
            0x801FA27C => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA318; return;
                } else {
                    cur_pc = 0x801FA284;
                }
            }
            0x801FA284 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), 0u32);
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[9] = n.r8((n.r[10] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA318; return;
                } else {
                    cur_pc = 0x801FA29C;
                }
            }
            0x801FA29C => {
                cyc += 19;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x5F)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r8((n.r[8] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FA2E8u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FA74C; return;
            }
            0x801FA2E8 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[2] as u32);
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA318; return;
                } else {
                    cur_pc = 0x801FA300;
                }
            }
            0x801FA300 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[10] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FA29C; return; }
                    cur_pc = 0x801FA29C;
                } else {
                    n.cycles = cyc; n.pc = 0x801FA318; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa318(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA318 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA210; return;
                } else {
                    cur_pc = 0x801FA32C;
                }
            }
            0x801FA32C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), 0u32);
                cur_pc = 0x801FA330;
            }
            0x801FA330 => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x0u64;
                n.r[9] = 0x0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x56BC), n.r[9] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x56C0), n.r[8] as u32);
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FA330; return; }
                    cur_pc = 0x801FA330;
                } else {
                    cur_pc = 0x801FA364;
                }
            }
            0x801FA364 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), 0u32);
                cur_pc = 0x801FA368;
            }
            0x801FA368 => {
                cyc += 18;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[13] as u32);
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA3D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FA3B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa3b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA3B0 => {
                cyc += 6;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[13] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FA3D0;
                } else {
                    cur_pc = 0x801FA3C8;
                }
            }
            0x801FA3C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801FA3D4;
                } else {
                    cur_pc = 0x801FA3D0;
                }
            }
            0x801FA3D0 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801FA3D4;
            }
            0x801FA3D4 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA524; return;
                } else {
                    cur_pc = 0x801FA3DC;
                }
            }
            0x801FA3DC => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), 0u32);
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA524; return;
                } else {
                    cur_pc = 0x801FA3F4;
                }
            }
            0x801FA3F4 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4B44)) as u64;
                n.r[12] = 0x1u64;
                n.r[13] = ((n.r[12] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.r[15] = n.r[10] & n.r[13];
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA4F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FA42C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa42c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA42C => {
                cyc += 22;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x5F)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                n.r[12] = 0x1u64;
                n.r[10] = 0xFFu64;
                n.r[13] = 0xFFu64;
                n.r[15] = 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FA484u64;
                n.r[6] = n.r[8];
                n.cycles = cyc; n.pc = 0x801FA74C; return;
            }
            0x801FA484 => {
                cyc += 5;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x5F)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[2] as u32);
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA4F8; return;
                } else {
                    cur_pc = 0x801FA498;
                }
            }
            0x801FA498 => {
                cyc += 4;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x80));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x6C));
                n.r[31] = 0xFFFFFFFF801FA4A8u64;
                n.r[6] = 0x43340000u64;
                n.cycles = cyc; n.pc = 0x801FD6B8; return;
            }
            0x801FA4A8 => {
                cyc += 8;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(60, 0, 8, 6);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA4D4; return;
                } else {
                    cur_pc = 0x801FA4C8;
                }
            }
            0x801FA4C8 => {
                cyc += 4;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(7, 16, 10, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x54));
                n.cycles = cyc; n.pc = 0x801FA4D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa4d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA4D4 => {
                cyc += 6;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(60, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FA4F8;
                } else {
                    cur_pc = 0x801FA4EC;
                }
            }
            0x801FA4EC => {
                cyc += 4;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x5F)) as i8 as i64 as u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x68));
                n.w8((n.r[29] as u32).wrapping_add(0x5E), n.r[9] as u8);
                cur_pc = 0x801FA4F8;
            }
            0x801FA4F8 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x801FA524;
                } else {
                    cur_pc = 0x801FA50C;
                }
            }
            0x801FA50C => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA3F4; return;
                } else {
                    cur_pc = 0x801FA524;
                }
            }
            0x801FA524 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA368; return;
                } else {
                    cur_pc = 0x801FA538;
                }
            }
            0x801FA538 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x64), 0u32);
                n.cycles = cyc; n.pc = 0x801FA53C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa53c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA53C => {
                cyc += 18;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[24] as u32);
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801FA5A4;
                } else {
                    cur_pc = 0x801FA584;
                }
            }
            0x801FA584 => {
                cyc += 6;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[24] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801FA5A4;
                } else {
                    cur_pc = 0x801FA59C;
                }
            }
            0x801FA59C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801FA5A8;
                } else {
                    cur_pc = 0x801FA5A4;
                }
            }
            0x801FA5A4 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801FA5A8;
            }
            0x801FA5A8 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA6C8; return;
                } else {
                    cur_pc = 0x801FA5B0;
                }
            }
            0x801FA5B0 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), 0u32);
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA6C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FA5C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa5c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA5C8 => {
                cyc += 24;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x5F)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[7] = n.r8((n.r[11] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                n.r[12] = 0x1u64;
                n.r[9] = 0xFFu64;
                n.r[24] = 0xFFu64;
                n.r[25] = 0x80u64;
                n.r[14] = 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FA628u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FA74C; return;
            }
            0x801FA628 => {
                cyc += 5;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x5F)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[2] as u32);
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA69C; return;
                } else {
                    cur_pc = 0x801FA63C;
                }
            }
            0x801FA63C => {
                cyc += 4;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x80));
                n.fpu_lwc1(14, (n.r[29] as u32).wrapping_add(0x6C));
                n.r[31] = 0xFFFFFFFF801FA64Cu64;
                n.r[6] = 0x43340000u64;
                n.cycles = cyc; n.pc = 0x801FD6B8; return;
            }
            0x801FA64C => {
                cyc += 8;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(60, 0, 8, 6);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA678; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FA66C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa66c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA66C => {
                cyc += 4;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_s(7, 16, 10, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x50));
                cur_pc = 0x801FA678;
            }
            0x801FA678 => {
                cyc += 6;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(60, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FA69C;
                } else {
                    cur_pc = 0x801FA690;
                }
            }
            0x801FA690 => {
                cyc += 4;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x5F)) as i8 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x68));
                n.w8((n.r[29] as u32).wrapping_add(0x5E), n.r[13] as u8);
                cur_pc = 0x801FA69C;
            }
            0x801FA69C => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x801FA6C8;
                } else {
                    cur_pc = 0x801FA6B0;
                }
            }
            0x801FA6B0 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[12] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA5C8; return;
                } else {
                    cur_pc = 0x801FA6C8;
                }
            }
            0x801FA6C8 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA53C; return;
                } else {
                    cur_pc = 0x801FA6DC;
                }
            }
            0x801FA6DC => {
                cyc += 9;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0x10000u64;
                n.r[10] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x56D8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FA700u64;
                n.r[5] = n.r[5] | 0x7000u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa700(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA700 => {
                cyc += 7;
                n.r[1] = 0x42340000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(60, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FA72C;
                } else {
                    cur_pc = 0x801FA71C;
                }
            }
            0x801FA71C => {
                cyc += 4;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x5E)) as i8 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[11] as u32, n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x801FA738;
                } else {
                    cur_pc = 0x801FA72C;
                }
            }
            0x801FA72C => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.w8(n.r[15] as u32, n.r[8] as u8);
                cur_pc = 0x801FA738;
            }
            0x801FA738 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa74c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA74C => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFED0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[7] as u32);
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x56FB)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x134), n.r[5] as u32);
                n.r[1] = 0x3F800000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[10] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x130), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x138), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[16] as u32);
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x30));
                n.w8((n.r[29] as u32).wrapping_add(0x117), n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0xBA), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[13] as u32);
                let b_taken = n.r[14] == n.r[15];
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC0));
                if b_taken {
                    cur_pc = 0x801FA7D8;
                } else {
                    cur_pc = 0x801FA7B0;
                }
            }
            0x801FA7B0 => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4B08)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA7F0; return;
                } else {
                    cur_pc = 0x801FA7D8;
                }
            }
            0x801FA7D8 => {
                cyc += 7;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xB3), n.r[11] as u8);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xB3)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x13F), n.r[13] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x13B), n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x801FA7F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa7f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA7F0 => {
                cyc += 6;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[4] = 0x0u64;
                n.r[5] = 0x1u64;
                n.r[7] = n.r[14];
                n.r[31] = 0xFFFFFFFF801FA808u64;
                n.r[6] = ((n.r[14] as i32) >> 31) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BF4; return;
            }
            0x801FA808 => {
                cyc += 11;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x56C0)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[1] as u32).wrapping_sub(0x56BC)) as i32 as i64 as u64;
                n.r[12] = n.r[2] & n.r[24];
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[3] & n.r[25];
                if b_taken {
                    cur_pc = 0x801FA83C;
                } else {
                    cur_pc = 0x801FA834;
                }
            }
            0x801FA834 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x801FA848;
                } else {
                    cur_pc = 0x801FA83C;
                }
            }
            0x801FA83C => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x116), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x801FA84C;
                } else {
                    cur_pc = 0x801FA848;
                }
            }
            0x801FA848 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x116), 0u64 as u8);
                cur_pc = 0x801FA84C;
            }
            0x801FA84C => {
                cyc += 6;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[4] = 0x0u64;
                n.r[5] = 0x1u64;
                n.r[7] = n.r[9];
                n.r[31] = 0xFFFFFFFF801FA864u64;
                n.r[6] = ((n.r[9] as i32) >> 31) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa864(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA864 => {
                cyc += 21;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFA940)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[3] as u32);
                n.r[10] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[9] = n.r[25] | n.r[13];
                n.r[8] = n.r[24] | n.r[12];
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                n.r[5] = 0x1u64;
                n.r[7] = n.r[11];
                n.r[31] = 0xFFFFFFFF801FA8B8u64;
                n.r[6] = ((n.r[11] as i32) >> 31) as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4BF4; return;
            }
            0x801FA8B8 => {
                cyc += 21;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFA940)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[3] as u32);
                n.r[14] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[11] = n.r[13] | n.r[9];
                n.r[10] = n.r[12] | n.r[8];
                n.w32(n.r[25] as u32, n.r[10] as u32);
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w8(n.r[14] as u32, n.r[15] as u8);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x116)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FA91C; return;
                } else {
                    cur_pc = 0x801FA90C;
                }
            }
            0x801FA90C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FA914u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.cycles = cyc; n.pc = 0x801FE760; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa914(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA914 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x801FA924;
                } else {
                    cur_pc = 0x801FA91C;
                }
            }
            0x801FA91C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC590; return;
                } else {
                    cur_pc = 0x801FA924;
                }
            }
            0x801FA924 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FA92Cu64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                n.cycles = cyc; n.pc = 0x80264BA4; return;
            }
            0x801FA92C => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x801FA94C;
                } else {
                    cur_pc = 0x801FA938;
                }
            }
            0x801FA938 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FA940u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.cycles = cyc; n.pc = 0x80264BA4; return;
            }
            0x801FA940 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x801FA954;
                } else {
                    cur_pc = 0x801FA94C;
                }
            }
            0x801FA94C => {
                cyc += 3;
                n.r[12] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0xBA), n.r[12] as u8);
                cur_pc = 0x801FA954;
            }
            0x801FA954 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x56FB)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                let b_taken = n.r[13] != n.r[8];
                if b_taken {
                    cur_pc = 0x801FA974;
                } else {
                    cur_pc = 0x801FA968;
                }
            }
            0x801FA968 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w8(n.r[10] as u32, n.r[9] as u8);
                cur_pc = 0x801FA974;
            }
            0x801FA974 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FA97Cu64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                n.cycles = cyc; n.pc = 0x80264BA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fa97c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FA97C => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAD08; return;
                } else {
                    cur_pc = 0x801FA988;
                }
            }
            0x801FA988 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FA990u64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.cycles = cyc; n.pc = 0x80264BA4; return;
            }
            0x801FA990 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAD08; return;
                } else {
                    cur_pc = 0x801FA99C;
                }
            }
            0x801FA99C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4A87)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FACF8; return;
                } else {
                    cur_pc = 0x801FA9AC;
                }
            }
            0x801FA9AC => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAA38; return;
                } else {
                    cur_pc = 0x801FA9D8;
                }
            }
            0x801FA9D8 => {
                cyc += 3;
                n.r[9] = n.r[11] & 0x1u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FACF8; return;
                } else {
                    cur_pc = 0x801FA9E4;
                }
            }
            0x801FA9E4 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x56FB)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                let b_taken = n.r[10] != n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FACF8; return;
                } else {
                    cur_pc = 0x801FA9F8;
                }
            }
            0x801FA9F8 => {
                cyc += 5;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAA2C; return;
                } else {
                    cur_pc = 0x801FAA0C;
                }
            }
            0x801FAA0C => {
                cyc += 6;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[10] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAA2C; return;
                } else {
                    cur_pc = 0x801FAA24;
                }
            }
            0x801FAA24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAA30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FAA2C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801faa2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FAA2C => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801FAA30;
            }
            0x801FAA30 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FACF8; return;
                } else {
                    cur_pc = 0x801FAA38;
                }
            }
            0x801FAA38 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80220000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x56DC)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FACEC; return;
                } else {
                    cur_pc = 0x801FAA48;
                }
            }
            0x801FAA48 => {
                cyc += 11;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[13] = 0xFFFFFFFF80220000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x54DC)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x54D8));
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[8] as u32);
                n.fpu_s(33, 8, 16, 0);
                let b_taken = (n.r[8] as i64) >= 0;
                n.fpu_w(32, 10, 6);
                if b_taken {
                    cur_pc = 0x801FAA84;
                } else {
                    cur_pc = 0x801FAA74;
                }
            }
            0x801FAA74 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 18);
                cur_pc = 0x801FAA84;
            }
            0x801FAA84 => {
                cyc += 15;
                n.r[1] = 0x404E0000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 4, 10, 0);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_d(2, 6, 4, 16);
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_add(0x368));
                n.fpu_d(3, 10, 6, 18);
                n.fpu_d(3, 16, 10, 4);
                n.fpu_d(60, 0, 16, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAAC8; return;
                } else {
                    cur_pc = 0x801FAAC0;
                }
            }
            0x801FAAC0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 20, 8, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAB24; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FAAC8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801faac8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FAAC8 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x54DC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[11] as u32);
                let b_taken = (n.r[11] as i64) >= 0;
                n.fpu_w(32, 18, 6);
                if b_taken {
                    cur_pc = 0x801FAAF8;
                } else {
                    cur_pc = 0x801FAAE8;
                }
            }
            0x801FAAE8 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 18, 18, 10);
                cur_pc = 0x801FAAF8;
            }
            0x801FAAF8 => {
                cyc += 12;
                n.r[1] = 0x404E0000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 4, 18, 0);
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_d(2, 8, 4, 16);
                n.fpu_mtc1(6, 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_add(0x370));
                n.fpu_d(3, 10, 8, 6);
                n.fpu_d(3, 20, 10, 18);
                cur_pc = 0x801FAB24;
            }
            0x801FAB24 => {
                cyc += 8;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_d(60, 0, 4, 20);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3FF00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAB5C; return;
                } else {
                    cur_pc = 0x801FAB44;
                }
            }
            0x801FAB44 => {
                cyc += 6;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(32, 8, 16, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x110));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAC40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FAB5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fab5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FAB5C => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x54DC)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x54D8));
                n.r[10] = ((n.r[12] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[10] as u32);
                n.fpu_s(33, 10, 6, 0);
                let b_taken = (n.r[10] as i64) >= 0;
                n.fpu_w(32, 4, 18);
                if b_taken {
                    cur_pc = 0x801FAB98;
                } else {
                    cur_pc = 0x801FAB88;
                }
            }
            0x801FAB88 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 16);
                cur_pc = 0x801FAB98;
            }
            0x801FAB98 => {
                cyc += 15;
                n.r[1] = 0x404E0000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 8, 4, 0);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_d(2, 18, 8, 6);
                n.fpu_mtc1(16, 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x378));
                n.fpu_d(3, 4, 18, 16);
                n.fpu_d(3, 6, 4, 8);
                n.fpu_d(60, 0, 6, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FABDC;
                } else {
                    cur_pc = 0x801FABD4;
                }
            }
            0x801FABD4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 22, 10, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAC38; return;
                } else {
                    cur_pc = 0x801FABDC;
                }
            }
            0x801FABDC => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80310000u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x54DC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[13] as u32);
                let b_taken = (n.r[13] as i64) >= 0;
                n.fpu_w(32, 16, 18);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAC0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FABFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fabfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FABFC => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 4);
                cur_pc = 0x801FAC0C;
            }
            0x801FAC0C => {
                cyc += 12;
                n.r[1] = 0x404E0000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 8, 16, 0);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_d(2, 10, 8, 6);
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x380));
                n.fpu_d(3, 4, 10, 18);
                n.fpu_d(3, 22, 4, 16);
                cur_pc = 0x801FAC38;
            }
            0x801FAC38 => {
                cyc += 3;
                n.fpu_d(32, 8, 22, 0);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x110));
                cur_pc = 0x801FAC40;
            }
            0x801FAC40 => {
                cyc += 9;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x110));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 10, 6, 0);
                n.fpu_d(50, 0, 10, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FAC84;
                } else {
                    cur_pc = 0x801FAC64;
                }
            }
            0x801FAC64 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80220000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x54C8)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x801FAC84;
                } else {
                    cur_pc = 0x801FAC74;
                }
            }
            0x801FAC74 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801FAC7Cu64;
                n.r[4] = n.r[8];
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x801FAC7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAD18; return;
                } else {
                    cur_pc = 0x801FAC84;
                }
            }
            0x801FAC84 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x54C8)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAD18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FAC94; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fac94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FAC94 => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x110));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 16, 4, 0);
                n.fpu_d(50, 0, 16, 8);
                let b_taken = n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAD18; return;
                } else {
                    cur_pc = 0x801FACB8;
                }
            }
            0x801FACB8 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x7B6C)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAD18; return;
                } else {
                    cur_pc = 0x801FACCC;
                }
            }
            0x801FACCC => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80220000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFAB38)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FACE4u64;
                n.r[5] = 0x7Cu64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x801FACE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAD18; return;
                } else {
                    cur_pc = 0x801FACEC;
                }
            }
            0x801FACEC => {
                cyc += 3;
                n.fpu_mtc1(6, 0u32);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x110));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAD18; return;
                } else {
                    cur_pc = 0x801FACF8;
                }
            }
            0x801FACF8 => {
                cyc += 4;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x110));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAD18; return;
                } else {
                    cur_pc = 0x801FAD08;
                }
            }
            0x801FAD08 => {
                cyc += 5;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x110));
                n.cycles = cyc; n.pc = 0x801FAD18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fad18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FAD18 => {
                cyc += 29;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10C), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x108), n.r[13] as u32);
                n.fpu_lwc1(4, (n.r[10] as u32).wrapping_add(0x24));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xEC));
                n.fpu_lwc1(16, (n.r[10] as u32).wrapping_add(0x28));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xE4));
                n.fpu_lwc1(8, (n.r[10] as u32).wrapping_add(0x2C));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xDC));
                n.fpu_lwc1(6, (n.r[13] as u32).wrapping_add(0x24));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xE8));
                n.fpu_lwc1(10, (n.r[13] as u32).wrapping_add(0x28));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0xE0));
                n.fpu_lwc1(18, (n.r[13] as u32).wrapping_add(0x2C));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(1, 16, 6, 4);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xD8));
                cur_pc = 0x801FAD88;
            }
            0x801FAD88 => {
                cyc += 5;
                n.fpu_s(1, 6, 6, 4);
                n.fpu_s(2, 4, 16, 6);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(1, 6, 10, 16);
                cur_pc = 0x801FAD98;
            }
            0x801FAD98 => {
                cyc += 8;
                n.fpu_s(1, 10, 10, 16);
                n.fpu_s(2, 16, 6, 10);
                n.fpu_s(1, 10, 18, 8);
                n.fpu_s(0, 6, 4, 16);
                n.fpu_s(1, 4, 18, 8);
                n.fpu_s(2, 16, 10, 4);
                n.r[31] = 0xFFFFFFFF801FADB8u64;
                n.fpu_s(0, 12, 6, 16);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fadb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FADB8 => {
                cyc += 15;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0xF8));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xF8));
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 8, 18, 0);
                n.r[1] = 0x402E0000u64;
                n.fpu_d(3, 4, 8, 10);
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(60, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FADFC;
                } else {
                    cur_pc = 0x801FADF4;
                }
            }
            0x801FADF4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 20, 4, 0);
                if b_taken {
                    cur_pc = 0x801FAE0C;
                } else {
                    cur_pc = 0x801FADFC;
                }
            }
            0x801FADFC => {
                cyc += 5;
                n.r[1] = 0x402E0000u64;
                n.fpu_mtc1(21, n.r[1] as u32);
                n.fpu_mtc1(20, 0u32);
                cur_pc = 0x801FAE0C;
            }
            0x801FAE0C => {
                cyc += 8;
                n.r[1] = 0x40080000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(60, 0, 20, 16);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x40080000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAE44; return;
                } else {
                    cur_pc = 0x801FAE2C;
                }
            }
            0x801FAE2C => {
                cyc += 6;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(13, 8, 18, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x118));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FAE9C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FAE44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fae44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FAE44 => {
                cyc += 14;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xF8));
                n.r[1] = 0x40400000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 6, 10, 0);
                n.r[1] = 0x402E0000u64;
                n.fpu_d(3, 16, 6, 4);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(60, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FAE84;
                } else {
                    cur_pc = 0x801FAE7C;
                }
            }
            0x801FAE7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 22, 16, 0);
                if b_taken {
                    cur_pc = 0x801FAE94;
                } else {
                    cur_pc = 0x801FAE84;
                }
            }
            0x801FAE84 => {
                cyc += 5;
                n.r[1] = 0x402E0000u64;
                n.fpu_mtc1(23, n.r[1] as u32);
                n.fpu_mtc1(22, 0u32);
                cur_pc = 0x801FAE94;
            }
            0x801FAE94 => {
                cyc += 3;
                n.fpu_d(13, 8, 22, 0);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x118));
                n.cycles = cyc; n.pc = 0x801FAE9C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fae9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FAE9C => {
                cyc += 27;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xEC));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xE8));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xE4));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xE0));
                n.fpu_s(2, 4, 10, 6);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xDC));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(2, 8, 18, 16);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xD8));
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x7FA4)) as u64;
                n.fpu_s(2, 16, 6, 18);
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_add(0x388));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0xFFFFFFFF80220000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x56F7)) as u64;
                n.fpu_s(0, 10, 4, 8);
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[25] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_s(0, 4, 10, 16);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x390));
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x56D8)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 4, 0);
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                cur_pc = 0x801FAF04;
            }
            0x801FAF04 => {
                cyc += 5;
                n.fpu_d(3, 18, 8, 6);
                n.fpu_mtc1(6, 0u32);
                n.r[13] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x801FAF14;
            }
            0x801FAF14 => {
                cyc += 3;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x11C), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x801FAF1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801faf1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FAF1C => {
                cyc += 10;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x12C), n.r[8] as u32);
                n.fpu_d(3, 16, 18, 10);
                n.fpu_d(32, 4, 16, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xCC));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xCC));
                n.fpu_s(62, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FAF4C;
                } else {
                    cur_pc = 0x801FAF44;
                }
            }
            0x801FAF44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801FAF50;
                } else {
                    cur_pc = 0x801FAF4C;
                }
            }
            0x801FAF4C => {
                cyc += 2;
                n.r[16] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x801FAF50;
            }
            0x801FAF50 => {
                cyc += 7;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xCC));
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(60, 0, 10, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FAF74;
                } else {
                    cur_pc = 0x801FAF6C;
                }
            }
            0x801FAF6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 24, 18, 0);
                if b_taken {
                    cur_pc = 0x801FAF7C;
                } else {
                    cur_pc = 0x801FAF74;
                }
            }
            0x801FAF74 => {
                cyc += 3;
                n.fpu_lwc1(24, (n.r[29] as u32).wrapping_add(0xCC));
                n.fpu_s(7, 24, 24, 0);
                cur_pc = 0x801FAF7C;
            }
            0x801FAF7C => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_add(0x398));
                n.fpu_s(33, 16, 24, 0);
                n.fpu_d(2, 8, 16, 4);
                n.fpu_d(13, 6, 8, 0);
                n.r[4] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF801FAF9Cu64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801faf9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FAF9C => {
                cyc += 24;
                n.multu(n.r[2] as u32, n.r[16] as u32);
                n.r[1] = 0x40300000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x3A0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.lo;
                n.fpu_mtc1(10, n.r[14] as u32);
                n.fpu_w(33, 18, 10);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x3A8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_d(3, 4, 18, 16);
                n.fpu_d(3, 6, 4, 8);
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x3B0));
                n.fpu_d(1, 18, 10, 6);
                n.fpu_d(32, 16, 18, 0);
                n.fpu_s(33, 4, 16, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC8));
                n.fpu_d(62, 0, 8, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801FB00C;
                } else {
                    cur_pc = 0x801FAFFC;
                }
            }
            0x801FAFFC => {
                cyc += 5;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x3B8));
                n.fpu_d(1, 6, 4, 10);
                n.fpu_d(32, 18, 6, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC8));
                cur_pc = 0x801FB00C;
            }
            0x801FB00C => {
                cyc += 8;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_add(0x3C0));
                n.fpu_s(33, 8, 16, 0);
                n.fpu_d(60, 0, 8, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB03C; return;
                } else {
                    cur_pc = 0x801FB02C;
                }
            }
            0x801FB02C => {
                cyc += 5;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x3C8));
                n.fpu_d(0, 6, 8, 10);
                n.fpu_d(32, 18, 6, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC8));
                n.cycles = cyc; n.pc = 0x801FB03C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb03c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB03C => {
                cyc += 11;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x3D0));
                n.fpu_s(33, 4, 16, 0);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.fpu_d(2, 10, 4, 8);
                n.w8((n.r[29] as u32).wrapping_add(0xBB), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x120), 0u32);
                n.fpu_d(32, 6, 10, 0);
                let b_taken = (n.r[11] as i64) <= 0;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC8));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC578; return;
                } else {
                    cur_pc = 0x801FB068;
                }
            }
            0x801FB068 => {
                cyc += 20;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[25] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[25] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x110));
                n.fpu_w(33, 10, 8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.fpu_s(33, 16, 18, 0);
                n.fpu_d(3, 6, 4, 10);
                n.fpu_mtc1(18, n.r[9] as u32);
                n.fpu_w(32, 8, 18);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_d(2, 10, 6, 4);
                n.fpu_d(60, 0, 16, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB0C4; return;
                } else {
                    cur_pc = 0x801FB0B8;
                }
            }
            0x801FB0B8 => {
                cyc += 3;
                n.fpu_d(32, 18, 16, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB100; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB0C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb0c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB0C4 => {
                cyc += 16;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.r[24] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[24] as u32);
                n.fpu_mtc1(8, 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.fpu_w(33, 4, 6);
                n.fpu_mtc1(16, n.r[13] as u32);
                n.fpu_d(3, 10, 8, 4);
                n.fpu_w(32, 18, 16);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_d(2, 8, 10, 6);
                n.fpu_d(32, 4, 8, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                cur_pc = 0x801FB100;
            }
            0x801FB100 => {
                cyc += 11;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 10, 18, 0);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC8));
                n.fpu_d(1, 6, 16, 10);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_d(2, 18, 6, 4);
                n.r[31] = 0xFFFFFFFF801FB12Cu64;
                n.fpu_d(32, 12, 18, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FB12C => {
                cyc += 3;
                n.fpu_s(6, 24, 0, 0);
                n.r[31] = 0xFFFFFFFF801FB138u64;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0xC8));
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FB138 => {
                cyc += 6;
                n.fpu_s(3, 16, 24, 0);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xC4));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC8));
                n.fpu_s(2, 12, 10, 8);
                n.r[31] = 0xFFFFFFFF801FB150u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xD4));
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FB150 => {
                cyc += 3;
                n.fpu_s(6, 24, 0, 0);
                n.r[31] = 0xFFFFFFFF801FB15Cu64;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0xC8));
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FB15C => {
                cyc += 4;
                n.fpu_s(3, 6, 24, 0);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x14B)) as u64;
                let b_taken = n.r[8] == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xD0));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB1C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB16C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb16c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB16C => {
                cyc += 7;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x3D8));
                n.fpu_s(33, 18, 4, 0);
                n.fpu_d(2, 10, 18, 16);
                n.r[31] = 0xFFFFFFFF801FB188u64;
                n.fpu_d(32, 12, 10, 0);
                n.cycles = cyc; n.pc = 0x802574F0; return;
            }
            0x801FB188 => {
                cyc += 16;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x118)) as i32 as i64 as u64;
                n.r[1] = 0x40500000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[1] = 0x3FF00000u64;
                n.fpu_w(32, 6, 8);
                n.fpu_mtc1(8, 0u32);
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_s(2, 4, 0, 6);
                n.fpu_s(33, 18, 4, 0);
                n.fpu_d(3, 10, 18, 16);
                n.fpu_d(0, 6, 10, 8);
                n.fpu_d(32, 4, 6, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC0));
                cur_pc = 0x801FB1C4;
            }
            0x801FB1C4 => {
                cyc += 18;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xD4));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xEC));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xD0));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xE8));
                n.fpu_s(2, 10, 18, 16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.fpu_s(2, 4, 8, 6);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC0));
                n.fpu_s(0, 16, 10, 4);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xE4));
                n.fpu_s(2, 10, 16, 6);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x104));
                n.fpu_s(2, 16, 18, 4);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xE0));
                n.fpu_s(2, 4, 8, 10);
                n.fpu_s(0, 10, 16, 4);
                n.cycles = cyc; n.pc = 0x801FB208; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb208(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB208 => {
                cyc += 12;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xDC));
                n.fpu_s(2, 16, 10, 6);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x100));
                n.fpu_s(2, 10, 18, 4);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xD8));
                n.fpu_s(2, 18, 8, 16);
                n.fpu_s(0, 4, 10, 18);
                n.fpu_s(2, 8, 4, 6);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xFC));
                n.r[11] = n.r8(n.r[14] as u32) as i8 as i64 as u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB3A8; return;
                } else {
                    cur_pc = 0x801FB238;
                }
            }
            0x801FB238 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB3A8; return;
                } else {
                    cur_pc = 0x801FB248;
                }
            }
            0x801FB248 => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7B6C)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB360; return;
                } else {
                    cur_pc = 0x801FB25C;
                }
            }
            0x801FB25C => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB2F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB268; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb268(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB268 => {
                cyc += 26;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[8] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0xF6)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x380)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0xF4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[4] = n.r[10];
                n.r[31] = 0xFFFFFFFF801FB2D0u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x8027690C; return;
            }
            0x801FB2D0 => {
                cyc += 5;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0xF2)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0xF0)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0xF6)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801FB2E4u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0xF4)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028BBF4; return;
            }
            0x801FB2E4 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(0, n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB3A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB2F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb2f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB2F0 => {
                cyc += 26;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0xF2)) as i32 as i64 as u64;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(0x380)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x104)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                n.r[4] = n.r[8];
                n.r[31] = 0xFFFFFFFF801FB358u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x8027690C; return;
            }
            0x801FB358 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB3A8; return;
                } else {
                    cur_pc = 0x801FB360;
                }
            }
            0x801FB360 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB3A8; return;
                } else {
                    cur_pc = 0x801FB36C;
                }
            }
            0x801FB36C => {
                cyc += 5;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x13F)) as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB394; return;
                } else {
                    cur_pc = 0x801FB380;
                }
            }
            0x801FB380 => {
                cyc += 5;
                n.fpu_mtc1(18, 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.fpu_w(32, 4, 18);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB3A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB394; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb394(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB394 => {
                cyc += 6;
                n.r[25] = 0xB4u64;
                n.fpu_mtc1(6, n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.fpu_swc1(8, n.r[24] as u32);
                cur_pc = 0x801FB3A8;
            }
            0x801FB3A8 => {
                cyc += 28;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x104));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(13, 10, 16, 0);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(17, 0u32);
                n.r[13] = n.fpu_mfc1(10);
                n.w16(n.r[8] as u32, n.r[13] as u16);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x100));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_s(13, 4, 18, 0);
                n.r[12] = n.fpu_mfc1(4);
                n.w16((n.r[15] as u32).wrapping_add(0x2), n.r[12] as u16);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xFC));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_s(13, 8, 6, 0);
                n.r[10] = n.fpu_mfc1(8);
                n.w16((n.r[25] as u32).wrapping_add(0x4), n.r[10] as u16);
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x56F4));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x104));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x56F0));
                n.fpu_s(2, 4, 10, 18);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x100));
                cur_pc = 0x801FB414;
            }
            0x801FB414 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_s(2, 10, 6, 8);
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x56EC));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xFC));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.cycles = cyc; n.pc = 0x801FB428; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb428(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB428 => {
                cyc += 12;
                n.fpu_s(0, 18, 4, 10);
                n.fpu_s(2, 4, 6, 8);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC0));
                n.fpu_s(0, 10, 18, 4);
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_add(0x3E0));
                n.fpu_s(3, 8, 10, 6);
                n.fpu_s(33, 18, 8, 0);
                n.fpu_d(3, 10, 18, 4);
                n.fpu_d(60, 0, 10, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FB470;
                } else {
                    cur_pc = 0x801FB458;
                }
            }
            0x801FB458 => {
                cyc += 6;
                n.fpu_mtc1(7, 0u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(32, 8, 6, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xBC));
                if b_taken {
                    cur_pc = 0x801FB4C8;
                } else {
                    cur_pc = 0x801FB470;
                }
            }
            0x801FB470 => {
                cyc += 23;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x56F4));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x104));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x56F0));
                n.fpu_s(2, 16, 18, 4);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x100));
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xFC));
                n.fpu_s(2, 8, 10, 6);
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x56EC));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(2, 6, 4, 10);
                n.fpu_s(0, 18, 16, 8);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC0));
                n.fpu_s(0, 16, 18, 6);
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_add(0x3E8));
                n.fpu_s(3, 4, 16, 8);
                n.fpu_s(33, 10, 4, 0);
                n.fpu_d(3, 6, 10, 18);
                n.fpu_d(32, 16, 6, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xBC));
                cur_pc = 0x801FB4C8;
            }
            0x801FB4C8 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x14B)) as u64;
                let b_taken = n.r[24] == 0u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB64C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB4D4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb4d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB4D4 => {
                cyc += 8;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x54C0));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(1, 10, 8, 4);
                n.fpu_s(60, 0, 18, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FB4FC;
                } else {
                    cur_pc = 0x801FB4F4;
                }
            }
            0x801FB4F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 24, 10, 0);
                if b_taken {
                    cur_pc = 0x801FB510;
                } else {
                    cur_pc = 0x801FB4FC;
                }
            }
            0x801FB4FC => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x54C0));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_s(1, 24, 6, 16);
                n.fpu_s(7, 24, 24, 0);
                cur_pc = 0x801FB510;
            }
            0x801FB510 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x3F0));
                n.fpu_s(33, 4, 24, 0);
                n.fpu_d(60, 0, 4, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    cur_pc = 0x801FB534;
                } else {
                    cur_pc = 0x801FB52C;
                }
            }
            0x801FB52C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_ldc1(20, (n.r[1] as u32).wrapping_add(0x3F8));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB578; return;
                } else {
                    cur_pc = 0x801FB534;
                }
            }
            0x801FB534 => {
                cyc += 9;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x54C0));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(1, 6, 18, 10);
                n.fpu_s(60, 0, 16, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FB560;
                } else {
                    cur_pc = 0x801FB558;
                }
            }
            0x801FB558 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 26, 6, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB574; return;
                } else {
                    cur_pc = 0x801FB560;
                }
            }
            0x801FB560 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x54C0));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_s(1, 26, 8, 4);
                n.fpu_s(7, 26, 26, 0);
                n.cycles = cyc; n.pc = 0x801FB574; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb574(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB574 => {
                cyc += 2;
                n.fpu_s(33, 20, 26, 0);
                cur_pc = 0x801FB578;
            }
            0x801FB578 => {
                cyc += 26;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x54BC));
                n.fpu_d(3, 10, 18, 20);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_sub(0x54B8));
                n.r[13] = 0x1u64;
                n.fpu_s(33, 6, 16, 0);
                n.fpu_s(33, 16, 18, 0);
                n.fpu_d(2, 8, 10, 6);
                n.fpu_d(2, 4, 8, 6);
                n.fpu_d(2, 10, 4, 16);
                n.r[9] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[13] as u32);
                n.fpu_d(36, 8, 10, 0);
                n.r[13] = n.fpu_cfc1(31);
                n.r[1] = n.r[13] & 0x4u64;
                n.r[13] = n.r[13] & 0x78u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB630; return;
                } else {
                    cur_pc = 0x801FB5E0;
                }
            }
            0x801FB5E0 => {
                cyc += 14;
                n.r[1] = 0x41E00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.r[13] = 0x1u64;
                n.fpu_d(1, 8, 10, 8);
                n.fpu_ctc1(31, n.r[13] as u32);
                n.fpu_d(36, 8, 8, 0);
                n.r[13] = n.fpu_cfc1(31);
                n.r[1] = n.r[13] & 0x4u64;
                n.r[13] = n.r[13] & 0x78u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB628; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB618; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb618(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB618 => {
                cyc += 4;
                n.r[13] = n.fpu_mfc1(8);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[13] = n.r[13] | n.r[1];
                if b_taken {
                    cur_pc = 0x801FB640;
                } else {
                    cur_pc = 0x801FB628;
                }
            }
            0x801FB628 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x801FB640;
                } else {
                    cur_pc = 0x801FB630;
                }
            }
            0x801FB630 => {
                cyc += 4;
                n.r[13] = n.fpu_mfc1(8);
                let b_taken = (n.r[13] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FB628; return; }
                    cur_pc = 0x801FB628;
                } else {
                    cur_pc = 0x801FB640;
                }
            }
            0x801FB640 => {
                cyc += 3;
                n.fpu_ctc1(31, n.r[9] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x801FB650;
                } else {
                    cur_pc = 0x801FB64C;
                }
            }
            0x801FB64C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), 0u32);
                cur_pc = 0x801FB650;
            }
            0x801FB650 => {
                cyc += 13;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 18, 6, 0);
                n.fpu_mtc1(11, 0u32);
                n.fpu_d(1, 16, 18, 4);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(60, 0, 10, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FB68C;
                } else {
                    cur_pc = 0x801FB684;
                }
            }
            0x801FB684 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 22, 16, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB6A8; return;
                } else {
                    cur_pc = 0x801FB68C;
                }
            }
            0x801FB68C => {
                cyc += 8;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 6, 8, 0);
                n.fpu_d(1, 22, 6, 18);
                n.fpu_d(7, 22, 22, 0);
                n.cycles = cyc; n.pc = 0x801FB6A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb6a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB6A8 => {
                cyc += 13;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 10, 4, 0);
                n.fpu_mtc1(7, 0u32);
                n.fpu_d(1, 8, 10, 16);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(60, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FB6E4;
                } else {
                    cur_pc = 0x801FB6DC;
                }
            }
            0x801FB6DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 20, 8, 0);
                if b_taken {
                    cur_pc = 0x801FB700;
                } else {
                    cur_pc = 0x801FB6E4;
                }
            }
            0x801FB6E4 => {
                cyc += 8;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 4, 18, 0);
                n.fpu_d(1, 20, 4, 10);
                n.fpu_d(7, 20, 20, 0);
                cur_pc = 0x801FB700;
            }
            0x801FB700 => {
                cyc += 10;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x15B)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x400));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(18, n.r[8] as u32);
                n.fpu_d(1, 8, 6, 22);
                let b_taken = (n.r[8] as i64) >= 0;
                n.fpu_w(32, 4, 18);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB738; return;
                } else {
                    cur_pc = 0x801FB728;
                }
            }
            0x801FB728 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 10);
                n.cycles = cyc; n.pc = 0x801FB738; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb738(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB738 => {
                cyc += 6;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x14F)) as u64;
                n.fpu_s(33, 6, 4, 0);
                n.fpu_mtc1(10, n.r[14] as u32);
                n.fpu_d(2, 18, 8, 6);
                let b_taken = (n.r[14] as i64) >= 0;
                n.fpu_w(32, 4, 10);
                if b_taken {
                    cur_pc = 0x801FB760;
                } else {
                    cur_pc = 0x801FB750;
                }
            }
            0x801FB750 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 8);
                cur_pc = 0x801FB760;
            }
            0x801FB760 => {
                cyc += 11;
                n.fpu_s(33, 6, 4, 0);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.fpu_d(2, 10, 20, 6);
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_d(0, 8, 10, 18);
                n.fpu_mtc1(10, n.r[12] as u32);
                n.fpu_d(2, 6, 8, 4);
                let b_taken = (n.r[12] as i64) >= 0;
                n.fpu_w(33, 18, 10);
                if b_taken {
                    cur_pc = 0x801FB7A0;
                } else {
                    cur_pc = 0x801FB78C;
                }
            }
            0x801FB78C => {
                cyc += 6;
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(0, 18, 18, 8);
                cur_pc = 0x801FB7A0;
            }
            0x801FB7A0 => {
                cyc += 5;
                n.fpu_d(0, 4, 6, 18);
                n.fpu_d(60, 0, 16, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB84C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB7B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb7b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB7B4 => {
                cyc += 11;
                n.r[15] = n.fpu_cfc1(31);
                n.r[11] = 0x1u64;
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x408));
                n.fpu_d(36, 8, 10, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    cur_pc = 0x801FB82C;
                } else {
                    cur_pc = 0x801FB7E0;
                }
            }
            0x801FB7E0 => {
                cyc += 13;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.r[11] = 0x1u64;
                n.fpu_d(1, 8, 10, 8);
                n.fpu_ctc1(31, n.r[11] as u32);
                n.fpu_d(36, 8, 8, 0);
                n.r[11] = n.fpu_cfc1(31);
                n.r[1] = n.r[11] & 0x4u64;
                n.r[11] = n.r[11] & 0x78u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x801FB824;
                } else {
                    cur_pc = 0x801FB814;
                }
            }
            0x801FB814 => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(8);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = n.r[11] | n.r[1];
                if b_taken {
                    cur_pc = 0x801FB83C;
                } else {
                    cur_pc = 0x801FB824;
                }
            }
            0x801FB824 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x801FB83C;
                } else {
                    cur_pc = 0x801FB82C;
                }
            }
            0x801FB82C => {
                cyc += 4;
                n.r[11] = n.fpu_mfc1(8);
                let b_taken = (n.r[11] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FB824; return; }
                    cur_pc = 0x801FB824;
                } else {
                    cur_pc = 0x801FB83C;
                }
            }
            0x801FB83C => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[15] as u32);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[10] as u32).wrapping_add(0xC), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBA30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB84C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb84c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB84C => {
                cyc += 13;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 18, 6, 0);
                n.fpu_mtc1(11, 0u32);
                n.fpu_d(1, 4, 18, 16);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(60, 0, 10, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FB888;
                } else {
                    cur_pc = 0x801FB880;
                }
            }
            0x801FB880 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 30, 4, 0);
                if b_taken {
                    cur_pc = 0x801FB8A4;
                } else {
                    cur_pc = 0x801FB888;
                }
            }
            0x801FB888 => {
                cyc += 8;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 6, 8, 0);
                n.fpu_d(1, 30, 6, 18);
                n.fpu_d(7, 30, 30, 0);
                cur_pc = 0x801FB8A4;
            }
            0x801FB8A4 => {
                cyc += 13;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 10, 16, 0);
                n.fpu_mtc1(7, 0u32);
                n.fpu_d(1, 8, 10, 4);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(60, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB8E0; return;
                } else {
                    cur_pc = 0x801FB8D8;
                }
            }
            0x801FB8D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 28, 8, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB8FC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB8E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb8e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB8E0 => {
                cyc += 8;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 16, 18, 0);
                n.fpu_d(1, 28, 16, 10);
                n.fpu_d(7, 28, 28, 0);
                cur_pc = 0x801FB8FC;
            }
            0x801FB8FC => {
                cyc += 8;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x15B)) as u64;
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(8, n.r[25] as u32);
                n.fpu_d(1, 6, 4, 30);
                let b_taken = (n.r[25] as i64) >= 0;
                n.fpu_w(32, 18, 8);
                if b_taken {
                    cur_pc = 0x801FB92C;
                } else {
                    cur_pc = 0x801FB91C;
                }
            }
            0x801FB91C => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 18, 18, 16);
                cur_pc = 0x801FB92C;
            }
            0x801FB92C => {
                cyc += 6;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x14F)) as u64;
                n.fpu_s(33, 10, 18, 0);
                n.fpu_mtc1(8, n.r[24] as u32);
                n.fpu_d(2, 4, 6, 10);
                let b_taken = (n.r[24] as i64) >= 0;
                n.fpu_w(32, 16, 8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FB954; return;
                } else {
                    cur_pc = 0x801FB944;
                }
            }
            0x801FB944 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 18);
                n.cycles = cyc; n.pc = 0x801FB954; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb954(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB954 => {
                cyc += 12;
                n.fpu_s(33, 6, 16, 0);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.fpu_d(2, 10, 28, 6);
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_d(0, 8, 10, 4);
                n.fpu_w(33, 10, 6);
                n.fpu_d(2, 16, 8, 18);
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[1] = 0x41F00000u64;
                if b_taken {
                    cur_pc = 0x801FB994;
                } else {
                    cur_pc = 0x801FB984;
                }
            }
            0x801FB984 => {
                cyc += 5;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_d(0, 10, 10, 4);
                cur_pc = 0x801FB994;
            }
            0x801FB994 => {
                cyc += 12;
                n.fpu_d(0, 8, 16, 10);
                n.r[8] = 0x1u64;
                n.r[13] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[8] as u32);
                n.fpu_d(36, 18, 8, 0);
                n.r[8] = n.fpu_cfc1(31);
                n.r[1] = n.r[8] & 0x4u64;
                n.r[8] = n.r[8] & 0x78u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBA10; return;
                } else {
                    cur_pc = 0x801FB9C4;
                }
            }
            0x801FB9C4 => {
                cyc += 13;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[8] = 0x1u64;
                n.fpu_d(1, 18, 8, 18);
                n.fpu_ctc1(31, n.r[8] as u32);
                n.fpu_d(36, 18, 18, 0);
                n.r[8] = n.fpu_cfc1(31);
                n.r[1] = n.r[8] & 0x4u64;
                n.r[8] = n.r[8] & 0x78u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBA08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FB9F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fb9f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FB9F8 => {
                cyc += 4;
                n.r[8] = n.fpu_mfc1(18);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[8] | n.r[1];
                if b_taken {
                    cur_pc = 0x801FBA20;
                } else {
                    cur_pc = 0x801FBA08;
                }
            }
            0x801FBA08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x801FBA20;
                } else {
                    cur_pc = 0x801FBA10;
                }
            }
            0x801FBA10 => {
                cyc += 4;
                n.r[8] = n.fpu_mfc1(18);
                let b_taken = (n.r[8] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FBA08; return; }
                    cur_pc = 0x801FBA08;
                } else {
                    cur_pc = 0x801FBA20;
                }
            }
            0x801FBA20 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[13] as u32);
                n.w8((n.r[14] as u32).wrapping_add(0xC), n.r[8] as u8);
                cur_pc = 0x801FBA30;
            }
            0x801FBA30 => {
                cyc += 13;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 4, 6, 0);
                n.fpu_mtc1(9, 0u32);
                n.fpu_d(1, 10, 4, 16);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(60, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FBA6C;
                } else {
                    cur_pc = 0x801FBA64;
                }
            }
            0x801FBA64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 22, 10, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBA88; return;
                } else {
                    cur_pc = 0x801FBA6C;
                }
            }
            0x801FBA6C => {
                cyc += 8;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_d(1, 22, 6, 4);
                n.fpu_d(7, 22, 22, 0);
                n.cycles = cyc; n.pc = 0x801FBA88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fba88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FBA88 => {
                cyc += 13;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 8, 16, 0);
                n.fpu_mtc1(7, 0u32);
                n.fpu_d(1, 18, 8, 10);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(60, 0, 6, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FBAC4;
                } else {
                    cur_pc = 0x801FBABC;
                }
            }
            0x801FBABC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 20, 18, 0);
                if b_taken {
                    cur_pc = 0x801FBAE0;
                } else {
                    cur_pc = 0x801FBAC4;
                }
            }
            0x801FBAC4 => {
                cyc += 8;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 16, 4, 0);
                n.fpu_d(1, 20, 16, 8);
                n.fpu_d(7, 20, 20, 0);
                cur_pc = 0x801FBAE0;
            }
            0x801FBAE0 => {
                cyc += 10;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x15F)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x410));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(4, n.r[12] as u32);
                n.fpu_d(1, 18, 6, 22);
                let b_taken = (n.r[12] as i64) >= 0;
                n.fpu_w(32, 16, 4);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBB18; return;
                } else {
                    cur_pc = 0x801FBB08;
                }
            }
            0x801FBB08 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 8);
                n.cycles = cyc; n.pc = 0x801FBB18; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fbb18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FBB18 => {
                cyc += 6;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x153)) as u64;
                n.fpu_s(33, 6, 16, 0);
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_d(2, 4, 18, 6);
                let b_taken = (n.r[15] as i64) >= 0;
                n.fpu_w(32, 16, 8);
                if b_taken {
                    cur_pc = 0x801FBB40;
                } else {
                    cur_pc = 0x801FBB30;
                }
            }
            0x801FBB30 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 18);
                cur_pc = 0x801FBB40;
            }
            0x801FBB40 => {
                cyc += 16;
                n.fpu_s(33, 6, 16, 0);
                n.r[1] = 0x40000000u64;
                n.fpu_d(2, 8, 20, 6);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.fpu_d(0, 18, 8, 4);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_d(2, 6, 18, 16);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_mtc1(16, n.r[11] as u32);
                n.fpu_w(33, 8, 16);
                n.fpu_d(2, 18, 6, 4);
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[1] = 0x41F00000u64;
                if b_taken {
                    cur_pc = 0x801FBB90;
                } else {
                    cur_pc = 0x801FBB80;
                }
            }
            0x801FBB80 => {
                cyc += 5;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(0, 8, 8, 6);
                cur_pc = 0x801FBB90;
            }
            0x801FBB90 => {
                cyc += 5;
                n.fpu_d(0, 4, 18, 8);
                n.fpu_d(60, 0, 10, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBC3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FBBA4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fbba4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FBBA4 => {
                cyc += 11;
                n.r[10] = n.fpu_cfc1(31);
                n.r[25] = 0x1u64;
                n.fpu_ctc1(31, n.r[25] as u32);
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_add(0x418));
                n.fpu_d(36, 6, 16, 0);
                n.r[25] = n.fpu_cfc1(31);
                n.r[1] = n.r[25] & 0x4u64;
                n.r[25] = n.r[25] & 0x78u64;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    cur_pc = 0x801FBC1C;
                } else {
                    cur_pc = 0x801FBBD0;
                }
            }
            0x801FBBD0 => {
                cyc += 13;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.r[25] = 0x1u64;
                n.fpu_d(1, 6, 16, 6);
                n.fpu_ctc1(31, n.r[25] as u32);
                n.fpu_d(36, 6, 6, 0);
                n.r[25] = n.fpu_cfc1(31);
                n.r[1] = n.r[25] & 0x4u64;
                n.r[25] = n.r[25] & 0x78u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x801FBC14;
                } else {
                    cur_pc = 0x801FBC04;
                }
            }
            0x801FBC04 => {
                cyc += 4;
                n.r[25] = n.fpu_mfc1(6);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[25] = n.r[25] | n.r[1];
                if b_taken {
                    cur_pc = 0x801FBC2C;
                } else {
                    cur_pc = 0x801FBC14;
                }
            }
            0x801FBC14 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x801FBC2C;
                } else {
                    cur_pc = 0x801FBC1C;
                }
            }
            0x801FBC1C => {
                cyc += 4;
                n.r[25] = n.fpu_mfc1(6);
                let b_taken = (n.r[25] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FBC14; return; }
                    cur_pc = 0x801FBC14;
                } else {
                    cur_pc = 0x801FBC2C;
                }
            }
            0x801FBC2C => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[24] as u32).wrapping_add(0xD), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBE30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FBC3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fbc3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FBC3C => {
                cyc += 13;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 8, 18, 0);
                n.fpu_mtc1(17, 0u32);
                n.fpu_d(1, 4, 8, 10);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(60, 0, 16, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FBC78;
                } else {
                    cur_pc = 0x801FBC70;
                }
            }
            0x801FBC70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 30, 4, 0);
                if b_taken {
                    cur_pc = 0x801FBC94;
                } else {
                    cur_pc = 0x801FBC78;
                }
            }
            0x801FBC78 => {
                cyc += 8;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 18, 6, 0);
                n.fpu_d(1, 30, 18, 8);
                n.fpu_d(7, 30, 30, 0);
                cur_pc = 0x801FBC94;
            }
            0x801FBC94 => {
                cyc += 13;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 16, 10, 0);
                n.fpu_mtc1(19, 0u32);
                n.fpu_d(1, 6, 16, 4);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(60, 0, 18, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBCD0; return;
                } else {
                    cur_pc = 0x801FBCC8;
                }
            }
            0x801FBCC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 28, 6, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBCEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FBCD0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fbcd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FBCD0 => {
                cyc += 8;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(1, 28, 10, 16);
                n.fpu_d(7, 28, 28, 0);
                cur_pc = 0x801FBCEC;
            }
            0x801FBCEC => {
                cyc += 8;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x15F)) as u64;
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_d(1, 18, 4, 30);
                let b_taken = (n.r[9] as i64) >= 0;
                n.fpu_w(32, 8, 6);
                if b_taken {
                    cur_pc = 0x801FBD1C;
                } else {
                    cur_pc = 0x801FBD0C;
                }
            }
            0x801FBD0C => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 8, 8, 10);
                cur_pc = 0x801FBD1C;
            }
            0x801FBD1C => {
                cyc += 6;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x153)) as u64;
                n.fpu_s(33, 16, 8, 0);
                n.fpu_mtc1(6, n.r[13] as u32);
                n.fpu_d(2, 4, 18, 16);
                let b_taken = (n.r[13] as i64) >= 0;
                n.fpu_w(32, 10, 6);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBD44; return;
                } else {
                    cur_pc = 0x801FBD34;
                }
            }
            0x801FBD34 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 8);
                n.cycles = cyc; n.pc = 0x801FBD44; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fbd44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FBD44 => {
                cyc += 16;
                n.fpu_s(33, 18, 10, 0);
                n.r[1] = 0x40000000u64;
                n.fpu_d(2, 16, 28, 18);
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xBC));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.fpu_d(0, 6, 16, 4);
                n.fpu_s(33, 16, 18, 0);
                n.fpu_d(2, 10, 6, 8);
                n.fpu_mtc1(6, n.r[8] as u32);
                n.fpu_w(33, 8, 6);
                n.fpu_d(2, 4, 10, 16);
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[1] = 0x41F00000u64;
                if b_taken {
                    cur_pc = 0x801FBD94;
                } else {
                    cur_pc = 0x801FBD84;
                }
            }
            0x801FBD84 => {
                cyc += 5;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(0, 8, 8, 18);
                cur_pc = 0x801FBD94;
            }
            0x801FBD94 => {
                cyc += 12;
                n.fpu_d(0, 10, 4, 8);
                n.r[12] = 0x1u64;
                n.r[14] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[12] as u32);
                n.fpu_d(36, 16, 10, 0);
                n.r[12] = n.fpu_cfc1(31);
                n.r[1] = n.r[12] & 0x4u64;
                n.r[12] = n.r[12] & 0x78u64;
                let b_taken = n.r[12] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBE10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FBDC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fbdc4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FBDC4 => {
                cyc += 13;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.r[12] = 0x1u64;
                n.fpu_d(1, 16, 10, 16);
                n.fpu_ctc1(31, n.r[12] as u32);
                n.fpu_d(36, 16, 16, 0);
                n.r[12] = n.fpu_cfc1(31);
                n.r[1] = n.r[12] & 0x4u64;
                n.r[12] = n.r[12] & 0x78u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x801FBE08;
                } else {
                    cur_pc = 0x801FBDF8;
                }
            }
            0x801FBDF8 => {
                cyc += 4;
                n.r[12] = n.fpu_mfc1(16);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[12] = n.r[12] | n.r[1];
                if b_taken {
                    cur_pc = 0x801FBE20;
                } else {
                    cur_pc = 0x801FBE08;
                }
            }
            0x801FBE08 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    cur_pc = 0x801FBE20;
                } else {
                    cur_pc = 0x801FBE10;
                }
            }
            0x801FBE10 => {
                cyc += 4;
                n.r[12] = n.fpu_mfc1(16);
                let b_taken = (n.r[12] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801FBE08; return; }
                    cur_pc = 0x801FBE08;
                } else {
                    cur_pc = 0x801FBE20;
                }
            }
            0x801FBE20 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.fpu_ctc1(31, n.r[14] as u32);
                n.w8((n.r[15] as u32).wrapping_add(0xD), n.r[12] as u8);
                cur_pc = 0x801FBE30;
            }
            0x801FBE30 => {
                cyc += 13;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(33, 18, 6, 0);
                n.fpu_mtc1(11, 0u32);
                n.fpu_d(1, 8, 18, 4);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(60, 0, 10, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBE6C; return;
                } else {
                    cur_pc = 0x801FBE64;
                }
            }
            0x801FBE64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 22, 8, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBE88; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FBE6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fbe6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FBE6C => {
                cyc += 8;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 6, 16, 0);
                n.fpu_d(1, 22, 6, 18);
                n.fpu_d(7, 22, 22, 0);
                cur_pc = 0x801FBE88;
            }
            0x801FBE88 => {
                cyc += 13;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 10, 4, 0);
                n.fpu_mtc1(7, 0u32);
                n.fpu_d(1, 16, 10, 8);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(60, 0, 6, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x801FBEC4;
                } else {
                    cur_pc = 0x801FBEBC;
                }
            }
            0x801FBEBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_d(6, 20, 16, 0);
                if b_taken {
                    cur_pc = 0x801FBEE0;
                } else {
                    cur_pc = 0x801FBEC4;
                }
            }
            0x801FBEC4 => {
                cyc += 8;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 4, 18, 0);
                n.fpu_d(1, 20, 4, 10);
                n.fpu_d(7, 20, 20, 0);
                cur_pc = 0x801FBEE0;
            }
            0x801FBEE0 => {
                cyc += 10;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x163)) as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_add(0x420));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(18, n.r[11] as u32);
                n.fpu_d(1, 16, 6, 22);
                let b_taken = (n.r[11] as i64) >= 0;
                n.fpu_w(32, 4, 18);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBF18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FBF08; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fbf08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FBF08 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 10);
                cur_pc = 0x801FBF18;
            }
            0x801FBF18 => {
                cyc += 6;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x157)) as u64;
                n.fpu_s(33, 6, 4, 0);
                n.fpu_mtc1(10, n.r[10] as u32);
                n.fpu_d(2, 18, 16, 6);
                let b_taken = (n.r[10] as i64) >= 0;
                n.fpu_w(32, 4, 10);
                if b_taken {
                    cur_pc = 0x801FBF40;
                } else {
                    cur_pc = 0x801FBF30;
                }
            }
            0x801FBF30 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 4, 4, 16);
                cur_pc = 0x801FBF40;
            }
            0x801FBF40 => {
                cyc += 20;
                n.fpu_s(33, 6, 4, 0);
                n.r[1] = 0x40000000u64;
                n.fpu_d(2, 10, 20, 6);
                n.fpu_mtc1(5, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.r[1] = 0x3FF00000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.fpu_d(0, 16, 10, 18);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xBC));
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_d(2, 6, 16, 4);
                n.fpu_s(33, 16, 18, 0);
                n.fpu_d(1, 4, 10, 16);
                n.fpu_mtc1(10, n.r[25] as u32);
                n.fpu_w(33, 16, 10);
                n.fpu_d(2, 18, 6, 4);
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[1] = 0x41F00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FBFA0; return;
                } else {
                    cur_pc = 0x801FBF90;
                }
            }
            0x801FBF90 => {
                cyc += 5;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(0, 16, 16, 6);
                n.cycles = cyc; n.pc = 0x801FBFA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801fbfa0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801FBFA0 => {
                cyc += 5;
                n.fpu_d(0, 4, 18, 16);
                n.fpu_d(60, 0, 8, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC04C; return;
                } else {
                    cur_pc = 0x801FBFB4;
                }
            }
            0x801FBFB4 => {
                cyc += 11;
                n.r[24] = n.fpu_cfc1(31);
                n.r[9] = 0x1u64;
                n.fpu_ctc1(31, n.r[9] as u32);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_add(0x428));
                n.fpu_d(36, 6, 10, 0);
                n.r[9] = n.fpu_cfc1(31);
                n.r[1] = n.r[9] & 0x4u64;
                n.r[9] = n.r[9] & 0x78u64;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC02C; return;
                } else {
                    cur_pc = 0x801FBFE0;
                }
            }
            0x801FBFE0 => {
                cyc += 13;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.r[9] = 0x1u64;
                n.fpu_d(1, 6, 10, 6);
                n.fpu_ctc1(31, n.r[9] as u32);
                n.fpu_d(36, 6, 6, 0);
                n.r[9] = n.fpu_cfc1(31);
                n.r[1] = n.r[9] & 0x4u64;
                n.r[9] = n.r[9] & 0x78u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801FC024; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801FC014; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

