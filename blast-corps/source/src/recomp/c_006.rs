// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801F2FF8 {
            if v_pc < 0x801F27E0 {
                if v_pc < 0x801F23A0 {
                    if v_pc < 0x801F2194 {
                        if v_pc >= 0x801F2000 && v_pc <= 0x801F2080 { f_801f2000(n); }
                        else                         if v_pc >= 0x801F2088 && v_pc <= 0x801F2100 { f_801f2088(n); }
                        else                         if v_pc >= 0x801F2108 && v_pc <= 0x801F2160 { f_801f2108(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F2194 && v_pc <= 0x801F2214 { f_801f2194(n); }
                        else                         if v_pc >= 0x801F221C && v_pc <= 0x801F2250 { f_801f221c(n); }
                        else                         if v_pc >= 0x801F2284 && v_pc <= 0x801F2284 { f_801f2284(n); }
                        else                         if v_pc >= 0x801F2300 && v_pc <= 0x801F238C { f_801f2300(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F2598 {
                        if v_pc >= 0x801F23A0 && v_pc <= 0x801F2414 { f_801f23a0(n); }
                        else                         if v_pc >= 0x801F2428 && v_pc <= 0x801F245C { f_801f2428(n); }
                        else                         if v_pc >= 0x801F2480 && v_pc <= 0x801F2480 { f_801f2480(n); }
                        else                         if v_pc >= 0x801F2500 && v_pc <= 0x801F2580 { f_801f2500(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F2598 && v_pc <= 0x801F25FC { f_801f2598(n); }
                        else                         if v_pc >= 0x801F2614 && v_pc <= 0x801F265C { f_801f2614(n); }
                        else                         if v_pc >= 0x801F26A4 && v_pc <= 0x801F26F8 { f_801f26a4(n); }
                        else                         if v_pc >= 0x801F2744 && v_pc <= 0x801F27B4 { f_801f2744(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801F2BFC {
                    if v_pc < 0x801F29D0 {
                        if v_pc >= 0x801F27E0 && v_pc <= 0x801F286C { f_801f27e0(n); }
                        else                         if v_pc >= 0x801F2878 && v_pc <= 0x801F2910 { f_801f2878(n); }
                        else                         if v_pc >= 0x801F2924 && v_pc <= 0x801F29C4 { f_801f2924(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F29D0 && v_pc <= 0x801F2A28 { f_801f29d0(n); }
                        else                         if v_pc >= 0x801F2A2C && v_pc <= 0x801F2AAC { f_801f2a2c(n); }
                        else                         if v_pc >= 0x801F2AC0 && v_pc <= 0x801F2B24 { f_801f2ac0(n); }
                        else                         if v_pc >= 0x801F2B60 && v_pc <= 0x801F2BE8 { f_801f2b60(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F2E38 {
                        if v_pc >= 0x801F2BFC && v_pc <= 0x801F2C9C { f_801f2bfc(n); }
                        else                         if v_pc >= 0x801F2CA0 && v_pc <= 0x801F2CA8 { f_801f2ca0(n); }
                        else                         if v_pc >= 0x801F2D28 && v_pc <= 0x801F2D90 { f_801f2d28(n); }
                        else                         if v_pc >= 0x801F2DA8 && v_pc <= 0x801F2E20 { f_801f2da8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F2E38 && v_pc <= 0x801F2EA0 { f_801f2e38(n); }
                        else                         if v_pc >= 0x801F2EAC && v_pc <= 0x801F2EAC { f_801f2eac(n); }
                        else                         if v_pc >= 0x801F2EF8 && v_pc <= 0x801F2EF8 { f_801f2ef8(n); }
                        else                         if v_pc >= 0x801F2F78 && v_pc <= 0x801F2FB8 { f_801f2f78(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801F37C8 {
                if v_pc < 0x801F3344 {
                    if v_pc < 0x801F3144 {
                        if v_pc >= 0x801F2FF8 && v_pc <= 0x801F3038 { f_801f2ff8(n); }
                        else                         if v_pc >= 0x801F3044 && v_pc <= 0x801F3044 { f_801f3044(n); }
                        else                         if v_pc >= 0x801F30C4 && v_pc <= 0x801F30C4 { f_801f30c4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F3144 && v_pc <= 0x801F31BC { f_801f3144(n); }
                        else                         if v_pc >= 0x801F31C4 && v_pc <= 0x801F31C4 { f_801f31c4(n); }
                        else                         if v_pc >= 0x801F3244 && v_pc <= 0x801F3244 { f_801f3244(n); }
                        else                         if v_pc >= 0x801F32C4 && v_pc <= 0x801F32C4 { f_801f32c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F3590 {
                        if v_pc >= 0x801F3344 && v_pc <= 0x801F3390 { f_801f3344(n); }
                        else                         if v_pc >= 0x801F33C0 && v_pc <= 0x801F343C { f_801f33c0(n); }
                        else                         if v_pc >= 0x801F3450 && v_pc <= 0x801F34D0 { f_801f3450(n); }
                        else                         if v_pc >= 0x801F34F0 && v_pc <= 0x801F355C { f_801f34f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F3590 && v_pc <= 0x801F3614 { f_801f3590(n); }
                        else                         if v_pc >= 0x801F3628 && v_pc <= 0x801F36B0 { f_801f3628(n); }
                        else                         if v_pc >= 0x801F36B4 && v_pc <= 0x801F3734 { f_801f36b4(n); }
                        else                         if v_pc >= 0x801F374C && v_pc <= 0x801F3764 { f_801f374c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801F3BF0 {
                    if v_pc < 0x801F39E4 {
                        if v_pc >= 0x801F37C8 && v_pc <= 0x801F3848 { f_801f37c8(n); }
                        else                         if v_pc >= 0x801F3874 && v_pc <= 0x801F391C { f_801f3874(n); }
                        else                         if v_pc >= 0x801F3928 && v_pc <= 0x801F3954 { f_801f3928(n); }
                        else                         if v_pc >= 0x801F3964 && v_pc <= 0x801F3964 { f_801f3964(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F39E4 && v_pc <= 0x801F39E4 { f_801f39e4(n); }
                        else                         if v_pc >= 0x801F3A64 && v_pc <= 0x801F3A64 { f_801f3a64(n); }
                        else                         if v_pc >= 0x801F3AE4 && v_pc <= 0x801F3AE4 { f_801f3ae4(n); }
                        else                         if v_pc >= 0x801F3B64 && v_pc <= 0x801F3BC8 { f_801f3b64(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F3DE4 {
                        if v_pc >= 0x801F3BF0 && v_pc <= 0x801F3C10 { f_801f3bf0(n); }
                        else                         if v_pc >= 0x801F3C70 && v_pc <= 0x801F3D08 { f_801f3c70(n); }
                        else                         if v_pc >= 0x801F3D14 && v_pc <= 0x801F3D24 { f_801f3d14(n); }
                        else                         if v_pc >= 0x801F3D64 && v_pc <= 0x801F3D64 { f_801f3d64(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F3DE4 && v_pc <= 0x801F3DE4 { f_801f3de4(n); }
                        else                         if v_pc >= 0x801F3E64 && v_pc <= 0x801F3EC8 { f_801f3e64(n); }
                        else                         if v_pc >= 0x801F3F00 && v_pc <= 0x801F3F8C { f_801f3f00(n); }
                        else                         if v_pc >= 0x801F3F94 && v_pc <= 0x801F3FF8 { f_801f3f94(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801F2000 || nxt > 0x801F3FF8 { return; }
    }
}

pub fn f_801f2000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2000 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                cur_pc = 0x801F2008;
            }
            0x801F2008 => {
                cyc += 31;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF78)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[15] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.r[25] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[14] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[12] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[14] = 0x2204u64;
                n.r[8] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x2801u64;
                n.r[10] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                cur_pc = 0x801F2080;
            }
            0x801F2080 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x8000u64;
                n.cycles = cyc; n.pc = 0x801F2088; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2088(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2088 => {
                cyc += 31;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x1001u64;
                n.r[25] = 0x10000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = 0x100000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB9000000u64;
                n.r[25] = n.r[25] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                cur_pc = 0x801F2100;
            }
            0x801F2100 => {
                cyc += 3;
                n.r[8] = 0xC180000u64;
                n.r[8] = n.r[8] | 0x4240u64;
                n.cycles = cyc; n.pc = 0x801F2108; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2108(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2108 => {
                cyc += 11;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), 0u32);
                cur_pc = 0x801F2130;
            }
            0x801F2130 => {
                cyc += 12;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2194; return;
                } else {
                    cur_pc = 0x801F2160;
                }
            }
            0x801F2160 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFC260000u64;
                n.r[8] = n.r[8] | 0xA00Au64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[15] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = 0x1F0C0000u64;
                n.r[10] = n.r[10] | 0x93FFu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F21F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F2194; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2194(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2194 => {
                cyc += 24;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[14] = 0x6000000u64;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFBC88)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFC260000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0xA1FFu64;
                n.r[12] = 0x1F140000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x92FFu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                cur_pc = 0x801F21F0;
            }
            0x801F21F0 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x74), 0u32);
                cur_pc = 0x801F21F4;
            }
            0x801F21F4 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                cur_pc = 0x801F21FC;
            }
            0x801F21FC => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x70C8)) as u64;
                cur_pc = 0x801F2214;
            }
            0x801F2214 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2224; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F221C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f221c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F221C => {
                cyc += 3;
                n.r[8] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[8] as u32);
                cur_pc = 0x801F2224;
            }
            0x801F2224 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x801F2244;
                } else {
                    cur_pc = 0x801F2238;
                }
            }
            0x801F2238 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F21FC; return;
                } else {
                    cur_pc = 0x801F2244;
                }
            }
            0x801F2244 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F238C; return;
                } else {
                    cur_pc = 0x801F2250;
                }
            }
            0x801F2250 => {
                cyc += 13;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4B80)) as u64;
                n.r[8] = 0x1u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << (n.r[15] as u32 & 31)) as i32 as i64 as u64;
                n.r[10] = n.r[24] & n.r[9];
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F238C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F2284; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2284(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2284 => {
                cyc += 31;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[1] = 0x3FF80000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(4, n.r[11] as u32);
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0x40040000u64;
                n.fpu_w(33, 6, 4);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.r[1] = 0x40100000u64;
                n.fpu_mtc1(16, 0u32);
                n.r[12] = 0x20u64;
                n.fpu_d(2, 10, 6, 8);
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(7, n.r[1] as u32);
                n.r[13] = 0x20u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.fpu_d(0, 18, 10, 16);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.fpu_d(0, 8, 10, 6);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_d(32, 16, 8, 0);
                n.r[6] = n.fpu_mfc1(4);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x18));
                n.r[7] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF801F2300u64;
                n.cycles = cyc; n.pc = 0x801FCE74; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2300(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2300 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[15] = 0x4300000u64;
                n.r[15] = n.r[15] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[8] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.r[25] = 0xA14u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[11] = 0x140000u64;
                n.r[11] = n.r[11] | 0x1E00u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                cur_pc = 0x801F2380;
            }
            0x801F2380 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[14] as u32);
                cur_pc = 0x801F238C;
            }
            0x801F238C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F21F4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F23A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f23a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F23A0 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (2i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2130; return;
                } else {
                    cur_pc = 0x801F23B4;
                }
            }
            0x801F23B4 => {
                cyc += 24;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.r[8] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0x300u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[25] as u32);
                n.w32(n.r[15] as u32, n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F2414u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x801F2414 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2428(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2428 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF10)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD08)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD0), 0u32);
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[14] as u32);
                cur_pc = 0x801F245C;
            }
            0x801F245C => {
                cyc += 9;
                n.r[1] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_sub(0xC), n.r[1] as u32);
                n.r[1] = n.r32((n.r[24] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_sub(0x8), n.r[1] as u32);
                n.r[1] = n.r32((n.r[24] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[9];
                n.w32((n.r[15] as u32).wrapping_sub(0x4), n.r[1] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F245C; return; }
                    cur_pc = 0x801F245C;
                } else {
                    n.cycles = cyc; n.pc = 0x801F2480; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2480(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2480 => {
                cyc += 33;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), 0u32);
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1E00)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[11] as u32);
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE0), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[11] as u32);
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBA000000u64;
                n.r[9] = n.r[9] | 0x1001u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0x10000u64;
                n.r[11] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[25] as u32);
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x1402u64;
                n.r[8] = 0x100000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFB9000000u64;
                n.r[15] = n.r[15] | 0x31Du64;
                n.cycles = cyc; n.pc = 0x801F2500; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2500(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2500 => {
                cyc += 32;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[12] = 0xC180000u64;
                n.r[12] = n.r[12] | 0x4240u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBB000000u64;
                n.r[8] = n.r[8] | 0x2801u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80000000u64;
                n.r[9] = n.r[9] | 0x8000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0x8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0xCA), n.r[15] as u8);
                cur_pc = 0x801F257C;
            }
            0x801F257C => {
                cyc += 2;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xCA)) as i8 as i64 as u64;
                cur_pc = 0x801F2580;
            }
            0x801F2580 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                let b_taken = n.r[13] == n.r[11];
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F25C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F2598; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2598(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2598 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[25] = 0x6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                cur_pc = 0x801F25C0;
            }
            0x801F25C0 => {
                cyc += 15;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[10] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xCA)) as u64;
                n.r[1] = if n.r[25] < 0x9u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F278C; return;
                } else {
                    cur_pc = 0x801F25FC;
                }
            }
            0x801F25FC => {
                cyc += 6;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[1] as u32).wrapping_sub(0xFB0)) as i32 as i64 as u64;
                let j_tgt = n.r[25] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2614(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2614 => {
                cyc += 18;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFC260000u64;
                n.r[15] = n.r[15] | 0xA1FFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.w32(n.r[10] as u32, n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0x1F140000u64;
                n.r[12] = n.r[12] | 0x933Fu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[11] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x94), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x95), 0u64 as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x96), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x97), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F278C; return;
                } else {
                    cur_pc = 0x801F265C;
                }
            }
            0x801F265C => {
                cyc += 18;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFC260000u64;
                n.r[25] = n.r[25] | 0xA00Au64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = 0x1F0C0000u64;
                n.r[24] = n.r[24] | 0x93FFu64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x94), n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x95), 0u64 as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x96), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x97), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F278C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F26A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f26a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F26A4 => {
                cyc += 21;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFC260000u64;
                n.r[11] = n.r[11] | 0xA1FFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = 0x1F0C0000u64;
                n.r[8] = n.r[8] | 0x933Fu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = 0x50u64;
                n.r[24] = 0x50u64;
                n.r[15] = 0x50u64;
                n.r[10] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x94), n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x95), n.r[15] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x96), n.r[24] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x97), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F278C; return;
                } else {
                    cur_pc = 0x801F26F8;
                }
            }
            0x801F26F8 => {
                cyc += 19;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFC260000u64;
                n.r[11] = n.r[11] | 0xA1FFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = 0x1F0C0000u64;
                n.r[8] = n.r[8] | 0x933Fu64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = 0xFFu64;
                n.r[24] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x94), n.r[24] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x97), n.r[9] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x95), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x96), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F278C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F2744; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2744(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2744 => {
                cyc += 19;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFC260000u64;
                n.r[12] = n.r[12] | 0xA1FFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[10] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = 0x1F0C0000u64;
                n.r[11] = n.r[11] | 0x933Fu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[8] = 0xFFu64;
                n.r[25] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x94), n.r[25] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x96), n.r[8] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x95), 0u64 as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x97), 0u64 as u8);
                cur_pc = 0x801F278C;
            }
            0x801F278C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), 0u32);
                cur_pc = 0x801F2790;
            }
            0x801F2790 => {
                cyc += 5;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0xCA)) as i8 as i64 as u64;
                n.r[16] = n.r[9] ^ 0x6u64;
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x801F27B4;
                } else {
                    cur_pc = 0x801F27A4;
                }
            }
            0x801F27A4 => {
                cyc += 4;
                n.r[16] = n.r[9] ^ 0x7u64;
                n.r[16] = if n.r[16] < 0x1u64 { 1 } else { 0 };
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F283C; return;
                } else {
                    cur_pc = 0x801F27B4;
                }
            }
            0x801F27B4 => {
                cyc += 11;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2800; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F27E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f27e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F27E0 => {
                cyc += 6;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[9] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801F2800;
                } else {
                    cur_pc = 0x801F27F8;
                }
            }
            0x801F27F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801F2804;
                } else {
                    cur_pc = 0x801F2800;
                }
            }
            0x801F2800 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x801F2804;
            }
            0x801F2804 => {
                cyc += 3;
                n.r[16] = if 0u64 < n.r[17] { 1 } else { 0 };
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x801F283C;
                } else {
                    cur_pc = 0x801F2810;
                }
            }
            0x801F2810 => {
                cyc += 12;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[16] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x4B08)) as u64;
                n.r[15] = n.r[16] ^ 0x4u64;
                n.r[15] = if 0u64 < n.r[15] { 1 } else { 0 };
                n.r[16] = n.r[15];
                cur_pc = 0x801F283C;
            }
            0x801F283C => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4B08)) as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0xCA)) as i8 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xC9), n.r[16] as u8);
                let b_taken = n.r[9] == n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2878; return;
                } else {
                    cur_pc = 0x801F286C;
                }
            }
            0x801F286C => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0xC9)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2BE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F2878; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2878(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2878 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF801F28A0u64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x801F1DA8; return;
            }
            0x801F28A0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2BE8; return;
                } else {
                    cur_pc = 0x801F28A8;
                }
            }
            0x801F28A8 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xC9)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2980; return;
                } else {
                    cur_pc = 0x801F28B4;
                }
            }
            0x801F28B4 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0xCB), 0u64 as u8);
                n.r[25] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2948; return;
                } else {
                    cur_pc = 0x801F28D0;
                }
            }
            0x801F28D0 => {
                cyc += 14;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4B44)) as u64;
                n.r[11] = 0x1u64;
                n.r[8] = ((n.r[11] as u32) << (n.r[10] as u32 & 31)) as i32 as i64 as u64;
                n.r[13] = n.r[15] & n.r[8];
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x801F2910;
                } else {
                    cur_pc = 0x801F2908;
                }
            }
            0x801F2908 => {
                cyc += 3;
                n.r[25] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0xCB), n.r[25] as u8);
                cur_pc = 0x801F2910;
            }
            0x801F2910 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2948; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F2924; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2924(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2924 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    cur_pc = 0x801F2948;
                } else {
                    cur_pc = 0x801F293C;
                }
            }
            0x801F293C => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xCB)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F28D0; return;
                } else {
                    cur_pc = 0x801F2948;
                }
            }
            0x801F2948 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xCB)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x801F2964;
                } else {
                    cur_pc = 0x801F2954;
                }
            }
            0x801F2954 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xCA)) as i8 as i64 as u64;
                n.r[1] = 0x6u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2BE8; return;
                } else {
                    cur_pc = 0x801F2964;
                }
            }
            0x801F2964 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0xCB)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x801F2980;
                } else {
                    cur_pc = 0x801F2970;
                }
            }
            0x801F2970 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xCA)) as i8 as i64 as u64;
                n.r[1] = 0x7u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2BE8; return;
                } else {
                    cur_pc = 0x801F2980;
                }
            }
            0x801F2980 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x706C)) as u64;
                n.r[14] = n.r[24] & 0x81u64;
                let b_taken = n.r[14] == 0u64;
                n.r[1] = 0x3FE00000u64;
                if b_taken {
                    cur_pc = 0x801F29B4;
                } else {
                    cur_pc = 0x801F29A8;
                }
            }
            0x801F29A8 => {
                cyc += 3;
                n.fpu_mtc1(4, n.r[1] as u32);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                if b_taken {
                    cur_pc = 0x801F29C4;
                } else {
                    cur_pc = 0x801F29B4;
                }
            }
            0x801F29B4 => {
                cyc += 5;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC4));
                cur_pc = 0x801F29C4;
            }
            0x801F29C4 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0xC9)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F29EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F29D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f29d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F29D0 => {
                cyc += 8;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0xF88));
                n.fpu_s(33, 10, 8, 0);
                n.fpu_d(0, 18, 10, 16);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC4));
                cur_pc = 0x801F29EC;
            }
            0x801F29EC => {
                cyc += 15;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC4));
                n.r[13] = 0x20u64;
                n.r[25] = 0x20u64;
                n.r[15] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F2A28u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x801FCE74; return;
            }
            0x801F2A28 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), 0u32);
                n.cycles = cyc; n.pc = 0x801F2A2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2a2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2A2C => {
                cyc += 32;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0xC), n.r[9] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x96)) as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0xD), n.r[8] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x95)) as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0xE), n.r[11] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x94)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F2AA8;
            }
            0x801F2AA8 => {
                cyc += 2;
                n.w8((n.r[12] as u32).wrapping_add(0xF), n.r[24] as u8);
                cur_pc = 0x801F2AAC;
            }
            0x801F2AAC => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F2A2C; return; }
                    cur_pc = 0x801F2A2C;
                } else {
                    n.cycles = cyc; n.pc = 0x801F2AC0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2ac0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2AC0 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r[9] & 0xFu64;
                n.w32((n.r[29] as u32).wrapping_add(0xD4), n.r[8] as u32);
                let b_taken = n.r[13] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2BE8; return;
                } else {
                    cur_pc = 0x801F2AE0;
                }
            }
            0x801F2AE0 => {
                cyc += 18;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = 0x4F00000u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[14] as u32);
                n.r[10] = n.r[10] | 0x100u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xD8), 0u32);
                cur_pc = 0x801F2B24;
            }
            0x801F2B24 => {
                cyc += 16;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.w32(n.r[25] as u32, n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = n.r[14] & 0xFFu64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[8] = n.r[13] & 0xFFu64;
                n.r[9] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F2B60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2b60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2B60 => {
                cyc += 18;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = n.r[12] & 0xFFu64;
                n.r[24] = n.r[9] | n.r[15];
                n.r[11] = n.r[24] | n.r[25];
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[8] as u32);
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F2BA4;
            }
            0x801F2BA4 => {
                cyc += 16;
                n.r[12] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[25] = n.r[24] & 0xFFu64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x1E)) as i32 as i64 as u64;
                n.r[13] = n.r[10] & 0xFFu64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = n.r[11] | n.r[8];
                n.r[15] = n.r[12] & 0xFFu64;
                n.r[14] = n.r[9] | n.r[15];
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (16i64) { 1 } else { 0 };
                cur_pc = 0x801F2BE0;
            }
            0x801F2BE0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2B24; return;
                } else {
                    cur_pc = 0x801F2BE8;
                }
            }
            0x801F2BE8 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xDC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xDC), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2790; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F2BFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2bfc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2BFC => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[9] as u32);
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[15] = n.r[9] & 0xFu64;
                if b_taken {
                    cur_pc = 0x801F2C20;
                } else {
                    cur_pc = 0x801F2C14;
                }
            }
            0x801F2C14 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x801F2C20;
                } else {
                    cur_pc = 0x801F2C1C;
                }
            }
            0x801F2C1C => {
                cyc += 2;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                cur_pc = 0x801F2C20;
            }
            0x801F2C20 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2D90; return;
                } else {
                    cur_pc = 0x801F2C28;
                }
            }
            0x801F2C28 => {
                cyc += 27;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[11] as u32);
                n.r[8] = n.r[9] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[10] as u32);
                n.r[14] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[24] = n.r[14] | n.r[1];
                n.r[10] = n.r[25] & 0xFFFFu64;
                n.r[13] = n.r[24] | n.r[10];
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), 0u32);
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[14] = n.r[8] & 0xFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2CA0; return;
                } else {
                    cur_pc = 0x801F2C94;
                }
            }
            0x801F2C94 => {
                cyc += 2;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2CA0; return;
                } else {
                    cur_pc = 0x801F2C9C;
                }
            }
            0x801F2C9C => {
                cyc += 2;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F2CA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2ca0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2CA0 => {
                cyc += 2;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2D88; return;
                } else {
                    cur_pc = 0x801F2CA8;
                }
            }
            0x801F2CA8 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[25] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = n.r[11] & 0xFFu64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[14] = n.r[8] & 0xFFu64;
                n.r[9] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = n.r[24] & 0xFFu64;
                n.r[25] = n.r[9] | n.r[15];
                n.r[13] = n.r[25] | n.r[10];
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[14] as u32);
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F2D28; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2d28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2D28 => {
                cyc += 18;
                n.r[24] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = n.r[25] & 0xFFu64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x1E)) as i32 as i64 as u64;
                n.r[8] = n.r[12] & 0xFFu64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = n.r[13] | n.r[14];
                n.r[15] = n.r[24] & 0xFFu64;
                n.r[11] = n.r[9] | n.r[15];
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xD8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD8), n.r[12] as u32);
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[13] = n.r[8] & 0xFu64;
                if b_taken {
                    cur_pc = 0x801F2D7C;
                } else {
                    cur_pc = 0x801F2D70;
                }
            }
            0x801F2D70 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x801F2D7C;
                } else {
                    cur_pc = 0x801F2D78;
                }
            }
            0x801F2D78 => {
                cyc += 2;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                cur_pc = 0x801F2D7C;
            }
            0x801F2D7C => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2CA8; return;
                } else {
                    cur_pc = 0x801F2D88;
                }
            }
            0x801F2D88 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xD4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xD0), n.r[14] as u32);
                cur_pc = 0x801F2D90;
            }
            0x801F2D90 => {
                cyc += 6;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0xCA)) as i8 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 24) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as i32) >> 24) as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.w8((n.r[29] as u32).wrapping_add(0xCA), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F257C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F2DA8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2da8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2DA8 => {
                cyc += 24;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE7000000u64;
                n.r[9] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0x1E00u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xE4), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F2E08u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x801F2E08 => {
                cyc += 6;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xE0)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F2E20 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[1] = 0x20000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x56F8)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x2A58u64;
                n.cycles = cyc; n.pc = 0x801F2E38; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2e38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2E38 => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[8] as u32);
                n.r[1] = 0x42C80000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0xF80));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x15C0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80210000u64;
                n.r[7] = 0x3FAA0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xCC), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC8), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[8] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[7] = n.r[7] | 0xAAABu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x7288)) as i32 as i64 as u64;
                n.r[6] = 0x42340000u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                cur_pc = 0x801F2EA0;
            }
            0x801F2EA0 => {
                cyc += 3;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.r[31] = 0xFFFFFFFF801F2EACu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x802D53B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2eac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2EAC => {
                cyc += 19;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.fpu_mtc1(10, 0u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(8, 0u32);
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF801F2EF8u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x802D62A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2ef8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2EF8 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB4000000u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0x7288)) as u64;
                n.r[25] = 0x1030000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = 0x1020000u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBB000000u64;
                n.r[10] = n.r[10] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x801F2F78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2f78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2F78 => {
                cyc += 17;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x8000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA0), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB8), 0u32);
                cur_pc = 0x801F2FB8;
            }
            0x801F2FB8 => {
                cyc += 17;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[24] = 0x4F00000u64;
                n.r[24] = n.r[24] | 0x100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[11] = 0x2000000u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x15C0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x801F2FF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f2ff8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F2FF8 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), 0u32);
                cur_pc = 0x801F3020;
            }
            0x801F3020 => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[1] = 0x2Bu64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as i32) >> 2) as i64 as u64;
                n.div(n.r[12] as i32, n.r[1] as i32);
                cur_pc = 0x801F3038;
            }
            0x801F3038 => {
                cyc += 3;
                n.r[13] = n.hi;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3188; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F3044; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3044(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3044 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFD100000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x728C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF5100000u64;
                n.r[8] = 0x7080000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x200u64;
                n.r[12] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF3000000u64;
                n.r[9] = 0x70F0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F30C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f30c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F30C4 => {
                cyc += 33;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0xF200u64;
                n.r[13] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFF5100000u64;
                n.r[8] = n.r[8] | 0x800u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[10] = 0x80000u64;
                n.r[10] = n.r[10] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[12] as u32);
                n.w32(n.r[15] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F3144; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3144 => {
                cyc += 18;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = 0x30000u64;
                n.r[24] = n.r[24] | 0xC03Cu64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[9] as u32);
                cur_pc = 0x801F3188;
            }
            0x801F3188 => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF801F3194u64;
                n.r[5] = 0x61A8u64;
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x801F3194 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[6] = n.r[16];
                n.r[5] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                let b_taken = (n.r[5] as i64) >= 0;
                n.r[12] = ((n.r[5] as i32) >> 2) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F31BC;
                } else {
                    cur_pc = 0x801F31B4;
                }
            }
            0x801F31B4 => {
                cyc += 3;
                n.r[1] = ((n.r[5] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 2) as i64 as u64;
                cur_pc = 0x801F31BC;
            }
            0x801F31BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F31C4u64;
                n.r[5] = n.r[12];
                n.cycles = cyc; n.pc = 0x801FDCA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f31c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F31C4 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0xA), 0u64 as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = 0x3C0u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x18), 0u64 as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[9] = 0x3C0u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x1A), n.r[11] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F3244; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3244(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3244 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[14] = 0x3C0u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x28), n.r[9] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[12] = 0x3C0u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x2A), n.r[14] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x38), n.r[12] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x3A), 0u64 as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F32C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f32c4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F32C4 => {
                cyc += 33;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[24] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFu64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[11] = n.r[9] & 0xFFu64;
                n.r[25] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0xFFu64;
                n.r[24] = n.r[25] | n.r[8];
                n.r[10] = n.r[24] | n.r[13];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[11] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = n.r[12] & 0xFFu64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = n.r[10] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x801F3344; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3344(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3344 => {
                cyc += 13;
                n.r[13] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x1E)) as i32 as i64 as u64;
                n.r[8] = n.r[25] & 0xFFu64;
                n.r[11] = n.r[13] | n.r[9];
                n.r[14] = n.r[11] | n.r[8];
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3020; return;
                } else {
                    cur_pc = 0x801F3378;
                }
            }
            0x801F3378 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (512i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F2FB8; return;
                } else {
                    cur_pc = 0x801F338C;
                }
            }
            0x801F338C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), 0u32);
                cur_pc = 0x801F3390;
            }
            0x801F3390 => {
                cyc += 12;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[11] as u32) as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8(n.r[24] as u32, n.r[8] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x2000u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB8), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F3390; return; }
                    cur_pc = 0x801F3390;
                } else {
                    n.cycles = cyc; n.pc = 0x801F33C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f33c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F33C0 => {
                cyc += 31;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.r[24] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0x2000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xCC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F343Cu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x801F343C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3450(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3450 => {
                cyc += 12;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7B6C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.div(n.r[9] as i32, n.r[1] as i32);
                cur_pc = 0x801F347C;
            }
            0x801F347C => {
                cyc += 22;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.lo;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                n.r[24] = 0xFFFFFFFFB4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x7F84)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                cur_pc = 0x801F34D0;
            }
            0x801F34D0 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0x4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7A10)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x7B50), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF801F34F0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f34f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F34F0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80210000u64;
                n.r[31] = 0xFFFFFFFF801F34FCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBE98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F374C; return;
            }
            0x801F34FC => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x7D58)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    cur_pc = 0x801F355C;
                } else {
                    cur_pc = 0x801F3510;
                }
            }
            0x801F3510 => {
                cyc += 20;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(4, (n.r[11] as u32).wrapping_add(0x2C));
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_add(0x7B54));
                n.fpu_lwc1(6, (n.r[11] as u32).wrapping_add(0x30));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(6, (n.r[1] as u32).wrapping_add(0x7B58));
                n.fpu_lwc1(8, (n.r[11] as u32).wrapping_add(0x34));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(8, (n.r[1] as u32).wrapping_add(0x7B5C));
                n.fpu_lwc1(10, (n.r[11] as u32).wrapping_add(0x20));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(10, (n.r[1] as u32).wrapping_add(0x7B60));
                n.fpu_lwc1(16, (n.r[11] as u32).wrapping_add(0x24));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(16, (n.r[1] as u32).wrapping_add(0x7B64));
                n.fpu_lwc1(18, (n.r[11] as u32).wrapping_add(0x28));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_swc1(18, (n.r[1] as u32).wrapping_add(0x7B68));
                cur_pc = 0x801F355C;
            }
            0x801F355C => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_add(0x7B54));
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_add(0x7B60));
                n.fpu_s(0, 8, 4, 6);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_add(0x7B64));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(18, (n.r[1] as u32).wrapping_add(0x7B68));
                n.r[1] = 0x3F800000u64;
                n.r[5] = n.fpu_mfc1(8);
                n.cycles = cyc; n.pc = 0x801F3590; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3590(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3590 => {
                cyc += 16;
                n.fpu_mtc1(8, 0u32);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_mtc1(4, 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80210000u64;
                n.r[7] = 0xFFFFFFFF80210000u64;
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x7B5C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x7B58)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F35D0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                n.cycles = cyc; n.pc = 0x802D62A8; return;
            }
            0x801F35D0 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[1] = 0xACB0u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F35E4u64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x801F4878; return;
            }
            0x801F35E4 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[7] = 0xFFFFFFFF801F0000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x36B0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF8270)) as i32 as i64 as u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF801F3600u64;
                n.r[6] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802595E0; return;
            }
            0x801F3600 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x43), 0u64 as u8);
                cur_pc = 0x801F3608;
            }
            0x801F3608 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3628; return;
                } else {
                    cur_pc = 0x801F3614;
                }
            }
            0x801F3614 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7B6C)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3660; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F3628; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3628(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3628 => {
                cyc += 15;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[25] = 0x6000000u64;
                n.r[11] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7D8C)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[11] as u32);
                cur_pc = 0x801F3660;
            }
            0x801F3660 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[1] = 0x3u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7D90)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F3688;
                } else {
                    cur_pc = 0x801F3680;
                }
            }
            0x801F3680 => {
                cyc += 3;
                n.r[14] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x43), n.r[14] as u8);
                cur_pc = 0x801F3688;
            }
            0x801F3688 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (7i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3608; return;
                } else {
                    cur_pc = 0x801F369C;
                }
            }
            0x801F369C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F36B0 => {
                cyc += 2;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.cycles = cyc; n.pc = 0x801F36B4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f36b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F36B4 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[14] as u32);
                n.r[15] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.div(n.r[8] as i32, n.r[1] as i32);
                n.r[9] = n.lo;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[12] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.div(n.r[24] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.fpu_lwc1(6, (n.r[11] as u32).wrapping_add(0x38));
                cur_pc = 0x801F3730;
            }
            0x801F3730 => {
                cyc += 2;
                n.fpu_lwc1(4, (n.r[9] as u32).wrapping_add(0x38));
                cur_pc = 0x801F3734;
            }
            0x801F3734 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_s(1, 8, 4, 6);
                n.fpu_s(13, 10, 8, 0);
                n.r[2] = n.fpu_mfc1(10);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f374c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F374C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3954; return;
                } else {
                    cur_pc = 0x801F3764;
                }
            }
            0x801F3764 => {
                cyc += 25;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_sub(0x421C));
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.fpu_lwc1(4, n.r[15] as u32);
                n.fpu_mtc1(10, 0u32);
                n.r[8] = n.lo;
                n.fpu_s(3, 8, 4, 6);
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[11] as u32);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x64));
                n.fpu_mtc1(18, 0u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x74));
                n.fpu_lwc1(16, (n.r[15] as u32).wrapping_add(0x8));
                n.fpu_s(50, 0, 16, 18);
                let b_taken = n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80210000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3820; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F37C8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f37c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F37C8 => {
                cyc += 23;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x4214));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0xF70));
                n.fpu_s(33, 6, 4, 0);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(2, 10, 6, 8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0xF68));
                n.r[1] = 0x404E0000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(3, 4, 10, 18);
                n.fpu_mtc1(18, 0u32);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_d(3, 8, 4, 6);
                n.fpu_lwc1(6, (n.r[15] as u32).wrapping_add(0x1C));
                n.fpu_d(2, 10, 8, 16);
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(3, 4, 10, 18);
                n.fpu_d(0, 16, 8, 4);
                n.fpu_d(32, 10, 16, 0);
                n.fpu_swc1(10, (n.r[15] as u32).wrapping_add(0x1C));
                cur_pc = 0x801F3820;
            }
            0x801F3820 => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.fpu_lwc1(18, (n.r[12] as u32).wrapping_add(0xC));
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[12] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F3848u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x801FD484; return;
            }
            0x801F3848 => {
                cyc += 11;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(7, 8, 6, 0);
                n.fpu_s(7, 16, 4, 0);
                n.fpu_s(7, 18, 10, 0);
                n.r[6] = n.fpu_mfc1(16);
                n.r[7] = n.fpu_mfc1(18);
                n.r[5] = n.fpu_mfc1(8);
                n.r[31] = 0xFFFFFFFF801F3874u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4F20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3874(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3874 => {
                cyc += 11;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x74));
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = n.fpu_mfc1(6);
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[6] = n.fpu_mfc1(6);
                n.r[7] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF801F38A0u64;
                n.r[4] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5AD4; return;
            }
            0x801F38A0 => {
                cyc += 10;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x7A10)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 6) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r[15];
                n.r[6] = ((n.r[15] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F38C8u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D56A0; return;
            }
            0x801F38C8 => {
                cyc += 15;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[12] as u32) << 6) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x7A10)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 6) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B50), n.r[12] as u32);
                n.r[4] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F3904u64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            0x801F3904 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F3910u64;
                n.r[5] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802D4EA0; return;
            }
            0x801F3910 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F391Cu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4C3C; return;
            }
            0x801F391C => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF801F3928u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F374C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3928(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3928 => {
                cyc += 11;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7B50)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7B50), n.r[15] as u32);
                n.r[12] = n.r32((n.r[13] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3764; return;
                } else {
                    cur_pc = 0x801F3954;
                }
            }
            0x801F3954 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3964(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3964 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[6] as u32);
                n.r[1] = 0x40500000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x421C));
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[14] as u32);
                n.fpu_lwc1(4, n.r[15] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 18, 16, 0);
                n.fpu_s(33, 6, 4, 0);
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.fpu_d(2, 10, 6, 8);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[8] = n.lo;
                n.r[9] = ((n.r[8] as u32) << 7) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[10] as u32) << 6) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F39E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f39e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F39E4 => {
                cyc += 33;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7690)) as i32 as i64 as u64;
                n.fpu_d(3, 4, 10, 18);
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[14] as u32);
                n.r[11] = 0xFFFFFFFFFA000000u64;
                n.r[11] = n.r[11] | 0xFFFFu64;
                n.fpu_d(32, 6, 4, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xA0));
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x19)) as u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[11] = n.r8((n.r[13] as u32).wrapping_add(0x1A)) as u64;
                n.r[8] = n.r[14] & 0xFFu64;
                n.r[10] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFu64;
                n.r[25] = ((n.r[24] as u32) << 24) as i32 as i64 as u64;
                n.r[12] = n.r[11] & 0xFFu64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F3A64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3a64(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3A64 => {
                cyc += 33;
                n.r[9] = n.r[25] | n.r[10];
                n.r[24] = n.r[15] | n.r[9];
                n.r[14] = n.r[24] | 0xFFu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB9000000u64;
                n.r[13] = n.r[13] | 0x31Du64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = 0x500000u64;
                n.r[12] = n.r[12] | 0x4240u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBA000000u64;
                n.r[14] = n.r[14] | 0xC02u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[25] = 0x2000u64;
                n.r[12] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[25] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x801F3AE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3ae4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3AE4 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[11] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[13] = 0x204u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBB000000u64;
                n.r[9] = n.r[9] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[14] = 0x20000000u64;
                n.r[14] = n.r[14] | 0x2000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFC110000u64;
                n.r[13] = n.r[13] | 0xFE23u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[15] as u32);
                n.w32(n.r[24] as u32, n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFF3F9u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F3B64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3b64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3B64 => {
                cyc += 16;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[16] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.div(n.r[16] as i32, n.r[1] as i32);
                n.r[14] = n.lo;
                n.r[16] = n.r[14];
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x801F3BAC;
                } else {
                    cur_pc = 0x801F3BA4;
                }
            }
            0x801F3BA4 => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    cur_pc = 0x801F3BBC;
                } else {
                    cur_pc = 0x801F3BAC;
                }
            }
            0x801F3BAC => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x5A80)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x801F3BC8;
                } else {
                    cur_pc = 0x801F3BBC;
                }
            }
            0x801F3BBC => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x5A7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[25] as u32);
                cur_pc = 0x801F3BC8;
            }
            0x801F3BC8 => {
                cyc += 10;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_lwc1(8, (n.r[10] as u32).wrapping_add(0x38));
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 16, 8, 0);
                n.fpu_d(60, 0, 10, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3C10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F3BF0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3bf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3BF0 => {
                cyc += 9;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xA0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0xF60));
                n.fpu_s(33, 4, 18, 0);
                n.fpu_d(2, 8, 4, 6);
                n.fpu_d(3, 10, 8, 16);
                n.fpu_d(32, 18, 10, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xA0));
                cur_pc = 0x801F3C10;
            }
            0x801F3C10 => {
                cyc += 25;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBD30)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.div(n.r[8] as i32, n.r[1] as i32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xA0));
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x7FA4)) as u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.r[25] = n.lo;
                n.r[11] = n.fpu_mfc1(6);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[11] as u32);
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x9E)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32) << 6) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7B70)) as i32 as i64 as u64;
                n.r[1] = 0x40800000u64;
                n.cycles = cyc; n.pc = 0x801F3C70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3c70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3C70 => {
                cyc += 9;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1280)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                cur_pc = 0x801F3C90;
            }
            0x801F3C90 => {
                cyc += 7;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.r[5] = 0x0u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[4] = n.r[12];
                n.r[31] = 0xFFFFFFFF801F3CACu64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x8027690C; return;
            }
            0x801F3CAC => {
                cyc += 3;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801F3CC0;
                } else {
                    cur_pc = 0x801F3CB8;
                }
            }
            0x801F3CB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[15];
                if b_taken {
                    cur_pc = 0x801F3CC8;
                } else {
                    cur_pc = 0x801F3CC0;
                }
            }
            0x801F3CC0 => {
                cyc += 3;
                n.r[16] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[16] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F3CC8;
            }
            0x801F3CC8 => {
                cyc += 16;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xA0));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 10, 16, 0);
                n.fpu_mtc1(6, n.r[16] as u32);
                n.fpu_d(3, 4, 10, 18);
                n.r[1] = 0x40B00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_w(33, 8, 6);
                n.fpu_d(0, 16, 8, 4);
                n.fpu_d(60, 0, 16, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F40C8; return;
                } else {
                    cur_pc = 0x801F3D08;
                }
            }
            0x801F3D08 => {
                cyc += 3;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3D1C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F3D14; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3d14(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3D14 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[24];
                if b_taken {
                    cur_pc = 0x801F3D24;
                } else {
                    cur_pc = 0x801F3D1C;
                }
            }
            0x801F3D1C => {
                cyc += 3;
                n.r[17] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                n.r[17] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F3D24;
            }
            0x801F3D24 => {
                cyc += 16;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xA0));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_mtc1(16, n.r[17] as u32);
                n.fpu_d(3, 4, 6, 8);
                n.r[1] = 0x40B00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_w(33, 10, 16);
                n.fpu_d(0, 18, 10, 4);
                n.fpu_d(60, 0, 18, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F40C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F3D64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3d64(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3D64 => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFFD700000u64;
                n.r[15] = 0xFFFFFFFFF5700000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[11] as u32);
                n.w32(n.r[8] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = 0x7050000u64;
                n.r[10] = n.r[10] | 0x8200u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = 0x77F0000u64;
                n.r[11] = n.r[11] | 0xF100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[8] as u32);
                n.w32(n.r[25] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F3DE4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3de4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3DE4 => {
                cyc += 33;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[15] as u32);
                n.w32(n.r[10] as u32, n.r[24] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFF5680000u64;
                n.r[10] = n.r[10] | 0x1000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = 0x50000u64;
                n.r[14] = n.r[14] | 0x8200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[8] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[9] as u32);
                n.w32(n.r[12] as u32, n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = 0xF0000u64;
                n.r[15] = n.r[15] | 0xC0FCu64;
                n.cycles = cyc; n.pc = 0x801F3E64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3e64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3E64 => {
                cyc += 14;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[25] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[14] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F3EA4;
                } else {
                    cur_pc = 0x801F3E9C;
                }
            }
            0x801F3E9C => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F3EA4;
            }
            0x801F3EA4 => {
                cyc += 7;
                n.r[8] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[8] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[13] = ((n.r[12] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F3EC8;
                } else {
                    cur_pc = 0x801F3EC0;
                }
            }
            0x801F3EC0 => {
                cyc += 3;
                n.r[1] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F3EC8;
            }
            0x801F3EC8 => {
                cyc += 14;
                n.r[15] = ((n.r[25] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x2), n.r[15] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFFFFF6u64;
                n.w16((n.r[10] as u32).wrapping_add(0x4), n.r[11] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x8), 0u64 as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0xA), 0u64 as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) >= 0;
                n.r[25] = ((n.r[12] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3F08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F3F00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3f00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3F00 => {
                cyc += 3;
                n.r[1] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F3F08;
            }
            0x801F3F08 => {
                cyc += 7;
                n.r[13] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x10), n.r[13] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[10] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F3F2C;
                } else {
                    cur_pc = 0x801F3F24;
                }
            }
            0x801F3F24 => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F3F2C;
            }
            0x801F3F2C => {
                cyc += 15;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x12), n.r[14] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[13] = 0x3F00u64;
                n.w16((n.r[9] as u32).wrapping_add(0x14), n.r[12] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x18), 0u64 as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x1A), n.r[13] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                let b_taken = (n.r[24] as i64) >= 0;
                n.r[10] = ((n.r[24] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F3F70;
                } else {
                    cur_pc = 0x801F3F68;
                }
            }
            0x801F3F68 => {
                cyc += 3;
                n.r[1] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F3F70;
            }
            0x801F3F70 => {
                cyc += 7;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x20), n.r[14] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                n.r[25] = ((n.r[9] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F3F94; return;
                } else {
                    cur_pc = 0x801F3F8C;
                }
            }
            0x801F3F8C => {
                cyc += 3;
                n.r[1] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F3F94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f3f94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F3F94 => {
                cyc += 16;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x22), n.r[13] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFFFFFFF6u64;
                n.r[10] = 0x3F00u64;
                n.w16((n.r[11] as u32).wrapping_add(0x24), n.r[24] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[8] = 0x3F00u64;
                n.w16((n.r[14] as u32).wrapping_add(0x28), n.r[10] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2A), n.r[8] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) >= 0;
                n.r[13] = ((n.r[25] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x801F3FDC;
                } else {
                    cur_pc = 0x801F3FD4;
                }
            }
            0x801F3FD4 => {
                cyc += 3;
                n.r[1] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x801F3FDC;
            }
            0x801F3FDC => {
                cyc += 7;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x30), n.r[15] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x9C)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[14] = ((n.r[10] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F4000; return;
                } else {
                    cur_pc = 0x801F3FF8;
                }
            }
            0x801F3FF8 => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[1] as i32) >> 1) as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F4000; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

