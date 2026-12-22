// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8027CF08 {
            if v_pc < 0x8027C720 {
                if v_pc < 0x8027C39C {
                    if v_pc < 0x8027C19C {
                        if v_pc >= 0x8027C024 && v_pc <= 0x8027C090 { f_8027c024(n); }
                        else                         if v_pc >= 0x8027C098 && v_pc <= 0x8027C118 { f_8027c098(n); }
                        else                         if v_pc >= 0x8027C11C && v_pc <= 0x8027C198 { f_8027c11c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027C19C && v_pc <= 0x8027C218 { f_8027c19c(n); }
                        else                         if v_pc >= 0x8027C21C && v_pc <= 0x8027C298 { f_8027c21c(n); }
                        else                         if v_pc >= 0x8027C29C && v_pc <= 0x8027C318 { f_8027c29c(n); }
                        else                         if v_pc >= 0x8027C31C && v_pc <= 0x8027C398 { f_8027c31c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027C50C {
                        if v_pc >= 0x8027C39C && v_pc <= 0x8027C418 { f_8027c39c(n); }
                        else                         if v_pc >= 0x8027C420 && v_pc <= 0x8027C4A8 { f_8027c420(n); }
                        else                         if v_pc >= 0x8027C4B8 && v_pc <= 0x8027C4C8 { f_8027c4b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027C50C && v_pc <= 0x8027C50C { f_8027c50c(n); }
                        else                         if v_pc >= 0x8027C58C && v_pc <= 0x8027C58C { f_8027c58c(n); }
                        else                         if v_pc >= 0x8027C60C && v_pc <= 0x8027C6A0 { f_8027c60c(n); }
                        else                         if v_pc >= 0x8027C6B8 && v_pc <= 0x8027C710 { f_8027c6b8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8027CAE8 {
                    if v_pc < 0x8027C8A4 {
                        if v_pc >= 0x8027C720 && v_pc <= 0x8027C720 { f_8027c720(n); }
                        else                         if v_pc >= 0x8027C7A4 && v_pc <= 0x8027C7A4 { f_8027c7a4(n); }
                        else                         if v_pc >= 0x8027C824 && v_pc <= 0x8027C824 { f_8027c824(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027C8A4 && v_pc <= 0x8027C8A4 { f_8027c8a4(n); }
                        else                         if v_pc >= 0x8027C924 && v_pc <= 0x8027C998 { f_8027c924(n); }
                        else                         if v_pc >= 0x8027C9C4 && v_pc <= 0x8027CA54 { f_8027c9c4(n); }
                        else                         if v_pc >= 0x8027CA58 && v_pc <= 0x8027CAE4 { f_8027ca58(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027CCC4 {
                        if v_pc >= 0x8027CAE8 && v_pc <= 0x8027CB74 { f_8027cae8(n); }
                        else                         if v_pc >= 0x8027CB78 && v_pc <= 0x8027CBB0 { f_8027cb78(n); }
                        else                         if v_pc >= 0x8027CBC4 && v_pc <= 0x8027CBC4 { f_8027cbc4(n); }
                        else                         if v_pc >= 0x8027CC44 && v_pc <= 0x8027CC44 { f_8027cc44(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027CCC4 && v_pc <= 0x8027CCC4 { f_8027ccc4(n); }
                        else                         if v_pc >= 0x8027CD44 && v_pc <= 0x8027CDB8 { f_8027cd44(n); }
                        else                         if v_pc >= 0x8027CDE4 && v_pc <= 0x8027CE74 { f_8027cde4(n); }
                        else                         if v_pc >= 0x8027CE78 && v_pc <= 0x8027CF04 { f_8027ce78(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8027D7C4 {
                if v_pc < 0x8027D350 {
                    if v_pc < 0x8027D0E4 {
                        if v_pc >= 0x8027CF08 && v_pc <= 0x8027CF94 { f_8027cf08(n); }
                        else                         if v_pc >= 0x8027CF98 && v_pc <= 0x8027D000 { f_8027cf98(n); }
                        else                         if v_pc >= 0x8027D038 && v_pc <= 0x8027D0D8 { f_8027d038(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027D0E4 && v_pc <= 0x8027D16C { f_8027d0e4(n); }
                        else                         if v_pc >= 0x8027D178 && v_pc <= 0x8027D188 { f_8027d178(n); }
                        else                         if v_pc >= 0x8027D208 && v_pc <= 0x8027D28C { f_8027d208(n); }
                        else                         if v_pc >= 0x8027D2B0 && v_pc <= 0x8027D310 { f_8027d2b0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027D550 {
                        if v_pc >= 0x8027D350 && v_pc <= 0x8027D350 { f_8027d350(n); }
                        else                         if v_pc >= 0x8027D3D0 && v_pc <= 0x8027D3D0 { f_8027d3d0(n); }
                        else                         if v_pc >= 0x8027D450 && v_pc <= 0x8027D450 { f_8027d450(n); }
                        else                         if v_pc >= 0x8027D4D0 && v_pc <= 0x8027D4D0 { f_8027d4d0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027D550 && v_pc <= 0x8027D5D8 { f_8027d550(n); }
                        else                         if v_pc >= 0x8027D5F4 && v_pc <= 0x8027D690 { f_8027d5f4(n); }
                        else                         if v_pc >= 0x8027D698 && v_pc <= 0x8027D714 { f_8027d698(n); }
                        else                         if v_pc >= 0x8027D73C && v_pc <= 0x8027D79C { f_8027d73c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8027DC10 {
                    if v_pc < 0x8027D974 {
                        if v_pc >= 0x8027D7C4 && v_pc <= 0x8027D86C { f_8027d7c4(n); }
                        else                         if v_pc >= 0x8027D874 && v_pc <= 0x8027D8E4 { f_8027d874(n); }
                        else                         if v_pc >= 0x8027D8F4 && v_pc <= 0x8027D96C { f_8027d8f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027D974 && v_pc <= 0x8027D9F0 { f_8027d974(n); }
                        else                         if v_pc >= 0x8027DA10 && v_pc <= 0x8027DA98 { f_8027da10(n); }
                        else                         if v_pc >= 0x8027DAA8 && v_pc <= 0x8027DB4C { f_8027daa8(n); }
                        else                         if v_pc >= 0x8027DB5C && v_pc <= 0x8027DBD8 { f_8027db5c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027DE0C {
                        if v_pc >= 0x8027DC10 && v_pc <= 0x8027DC84 { f_8027dc10(n); }
                        else                         if v_pc >= 0x8027DCA0 && v_pc <= 0x8027DD20 { f_8027dca0(n); }
                        else                         if v_pc >= 0x8027DD24 && v_pc <= 0x8027DD88 { f_8027dd24(n); }
                        else                         if v_pc >= 0x8027DD8C && v_pc <= 0x8027DE08 { f_8027dd8c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027DE0C && v_pc <= 0x8027DE88 { f_8027de0c(n); }
                        else                         if v_pc >= 0x8027DE8C && v_pc <= 0x8027DF08 { f_8027de8c(n); }
                        else                         if v_pc >= 0x8027DF0C && v_pc <= 0x8027DF88 { f_8027df0c(n); }
                        else                         if v_pc >= 0x8027DF8C && v_pc <= 0x8027DFF4 { f_8027df8c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8027C024 || nxt > 0x8027DFF4 { return; }
    }
}

pub fn f_8027c024(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C024 => {
                cyc += 6;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), n.r[8] as u16);
                n.r[10] = n.fpu_mfc1(4);
                n.fpu_w(32, 10, 10);
                n.r[11] = ((n.r[10] as i32) >> 5) as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.w16((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u16);
                if b_taken {
                    cur_pc = 0x8027C04C;
                } else {
                    cur_pc = 0x8027C03C;
                }
            }
            0x8027C03C => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 10, 10, 16);
                cur_pc = 0x8027C04C;
            }
            0x8027C04C => {
                cyc += 10;
                n.r[5] = n.fpu_mfc1(10);
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8027C074u64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            0x8027C074 => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x236C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[10];
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C098; return;
                } else {
                    cur_pc = 0x8027C090;
                }
            }
            0x8027C090 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C11C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027C098; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c098(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C098 => {
                cyc += 18;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x236F)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x236F)) as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C16), n.r[11] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x236F), n.r[15] as u8);
                n.r[1] = 0x50u64;
                n.r[24] = n.r[15] & 0xFFu64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8027C0E4;
                } else {
                    cur_pc = 0x8027C0E0;
                }
            }
            0x8027C0E0 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x236F), 0u64 as u8);
                cur_pc = 0x8027C0E4;
            }
            0x8027C0E4 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x2370)) as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x236F)) as u64;
                let b_taken = n.r[25] != n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C11C; return;
                } else {
                    cur_pc = 0x8027C0FC;
                }
            }
            0x8027C0FC => {
                cyc += 7;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2370), n.r[10] as u8);
                n.r[1] = 0x50u64;
                n.r[8] = n.r[10] & 0xFFu64;
                let b_taken = n.r[8] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C11C; return;
                } else {
                    cur_pc = 0x8027C118;
                }
            }
            0x8027C118 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x2370), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x8027C11C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c11c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C11C => {
                cyc += 32;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x38));
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x236F)) as u64;
                n.fpu_s(13, 18, 6, 0);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x34));
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = n.fpu_mfc1(18);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x236F)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 4, 8, 0);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0xC3)) as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as i32) >> 16) as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x236F)) as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x38));
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C15), n.r[12] as u8);
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.fpu_mfc1(4);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 16, 10, 0);
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x30)) as i16 as i64 as u64;
                cur_pc = 0x8027C198;
            }
            0x8027C198 => {
                cyc += 2;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x8027C19C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c19c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C19C => {
                cyc += 32;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x236F)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C30), n.r[10] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x34));
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.fpu_mfc1(16);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C2E), n.r[12] as u16);
                n.r[13] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x236F)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 6, 0);
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x236F)) as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x38));
                n.w16((n.r[1] as u32).wrapping_sub(0x2C2C), n.r[10] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8027C218;
            }
            0x8027C218 => {
                cyc += 2;
                n.r[24] = ((n.r[12] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027C21C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c21c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C21C => {
                cyc += 32;
                n.r[12] = n.fpu_mfc1(18);
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 4, 8, 0);
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x30)) as i16 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x236F)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C2A), n.r[24] as u16);
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x34));
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.fpu_mfc1(4);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C28), n.r[10] as u16);
                n.r[13] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x236F)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 16, 10, 0);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                cur_pc = 0x8027C298;
            }
            0x8027C298 => {
                cyc += 2;
                n.r[9] = ((n.r[12] as i32) >> 16) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027C29C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c29c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C29C => {
                cyc += 32;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C26), n.r[24] as u16);
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x236F)) as u64;
                n.r[10] = n.fpu_mfc1(16);
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x38));
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x236F)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C24), n.r[25] as u16);
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 18, 6, 0);
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x236F)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C22), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                cur_pc = 0x8027C318;
            }
            0x8027C318 => {
                cyc += 2;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027C31C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c31c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C31C => {
                cyc += 32;
                n.r[12] = n.fpu_mfc1(18);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x34));
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x236F)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C20), n.r[25] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_s(13, 4, 8, 0);
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as i32) >> 16) as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C1E), n.r[14] as u16);
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x236F)) as u64;
                n.r[24] = n.fpu_mfc1(4);
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x236F)) as u64;
                n.r[13] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                cur_pc = 0x8027C398;
            }
            0x8027C398 => {
                cyc += 2;
                n.r[8] = ((n.r[9] as i32) >> 16) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027C39C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c39c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C39C => {
                cyc += 32;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C1C), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x236F)) as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2C1A), n.r[14] as u16);
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0xBF)) as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x236E)) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C18), n.r[25] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x93)) as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C17), n.r[24] as u8);
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x236E), n.r[11] as u8);
                n.r[14] = n.r[11] & 0xFFu64;
                n.r[1] = if (n.r[14] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                cur_pc = 0x8027C418;
            }
            0x8027C418 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C4A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027C420; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c420(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C420 => {
                cyc += 19;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x236F)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x236E), 0u64 as u8);
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x236F)) as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2C16), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x236F), n.r[9] as u8);
                n.r[1] = 0x50u64;
                n.r[24] = n.r[9] & 0xFFu64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8027C470;
                } else {
                    cur_pc = 0x8027C46C;
                }
            }
            0x8027C46C => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x236F), 0u64 as u8);
                cur_pc = 0x8027C470;
            }
            0x8027C470 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x2370)) as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x236F)) as u64;
                let b_taken = n.r[12] != n.r[8];
                if b_taken {
                    cur_pc = 0x8027C4A8;
                } else {
                    cur_pc = 0x8027C488;
                }
            }
            0x8027C488 => {
                cyc += 7;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2370), n.r[11] as u8);
                n.r[1] = 0x50u64;
                n.r[14] = n.r[11] & 0xFFu64;
                let b_taken = n.r[14] != n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8027C4A8;
                } else {
                    cur_pc = 0x8027C4A4;
                }
            }
            0x8027C4A4 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x2370), 0u64 as u8);
                cur_pc = 0x8027C4A8;
            }
            0x8027C4A8 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x236C), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x8027C4B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c4b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C4B8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027C4C8 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[5] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x2370)) as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x3C30)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x97), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x8C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x88), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF8027C50Cu64;
                n.w8((n.r[29] as u32).wrapping_add(0x9B), n.r[24] as u8);
                n.cycles = cyc; n.pc = 0x8027D5AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c50c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C50C => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE7000000u64;
                n.r[24] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0x1402u64;
                n.r[11] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x31Du64;
                n.r[13] = 0x500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x41C8u64;
                n.r[25] = 0xFFFFFFFFB6000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x8027C58C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c58c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C58C => {
                cyc += 33;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = 0x204u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBB000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFCFF0000u64;
                n.r[15] = n.r[15] | 0xFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFD0000u64;
                n.r[25] = n.r[25] | 0xF8FCu64;
                n.cycles = cyc; n.pc = 0x8027C60C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c60c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C60C => {
                cyc += 21;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D310; return;
                } else {
                    cur_pc = 0x8027C660;
                }
            }
            0x8027C660 => {
                cyc += 13;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x236F)) as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x9A), n.r[15] as u8);
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[15] == n.r[10];
                n.w8((n.r[29] as u32).wrapping_add(0x6B), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C6F0; return;
                } else {
                    cur_pc = 0x8027C694;
                }
            }
            0x8027C694 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x1A)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C6F0; return;
                } else {
                    cur_pc = 0x8027C6A0;
                }
            }
            0x8027C6A0 => {
                cyc += 6;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[1] = 0x50u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = n.r[13] & 0xFFu64;
                let b_taken = n.r[14] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x9B), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C6BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027C6B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c6b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C6B8 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x9B), 0u64 as u8);
                cur_pc = 0x8027C6BC;
            }
            0x8027C6BC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x236F)) as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                let b_taken = n.r[24] == n.r[25];
                if b_taken {
                    cur_pc = 0x8027C6F0;
                } else {
                    cur_pc = 0x8027C6D0;
                }
            }
            0x8027C6D0 => {
                cyc += 8;
                n.r[9] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x2C16)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C6A0; return;
                } else {
                    cur_pc = 0x8027C6F0;
                }
            }
            0x8027C6F0 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x236F)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x99), n.r[10] as u8);
                let b_taken = n.r[10] != n.r[8];
                if b_taken {
                    cur_pc = 0x8027C710;
                } else {
                    cur_pc = 0x8027C708;
                }
            }
            0x8027C708 => {
                cyc += 3;
                n.r[11] = 0x1u64;
                n.w8((n.r[29] as u32).wrapping_add(0x97), n.r[11] as u8);
                cur_pc = 0x8027C710;
            }
            0x8027C710 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x9A)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x99)) as u64;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D2E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027C720; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c720(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C720 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[24] = 0x6000000u64;
                n.r[11] = 0x2000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(0x3C30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x9A)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x99)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[24] = 0x7FFFu64;
                n.r[25] = 0x7FFFu64;
                n.r[14] = 0x7FFFu64;
                n.r[10] = 0xFFFFFFFFFFFF8000u64;
                n.r[15] = 0xFFFFFFFFFFFF8000u64;
                n.r[9] = 0xFFFFFFFFFFFF8000u64;
                n.w16((n.r[29] as u32).wrapping_add(0x82), n.r[14] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x80), n.r[25] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x7E), n.r[24] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x7A), n.r[15] as u16);
                n.w16((n.r[29] as u32).wrapping_add(0x78), n.r[10] as u16);
                n.w8((n.r[29] as u32).wrapping_add(0x98), n.r[11] as u8);
                let b_taken = n.r[11] == n.r[12];
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CBA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027C7A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c7a4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C7A4 => {
                cyc += 33;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2C30)) as i16 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x2000), n.r[25] as u16);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x2C2E)) as i16 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x2002), n.r[12] as u16);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027C824; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c824(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C824 => {
                cyc += 33;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x2C2C)) as i16 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x2004), n.r[10] as u16);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x2C18)) as u64;
                n.r[11] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x200F), n.r[24] as u8);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x2C2A)) as i16 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[10] as u32);
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x2000), n.r[12] as u16);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027C8A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c8a4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C8A4 => {
                cyc += 33;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x2C28)) as i16 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x2002), n.r[14] as u16);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[12] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x2C26)) as i16 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x2004), n.r[11] as u16);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x2C18)) as u64;
                n.r[8] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027C924; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c924(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C924 => {
                cyc += 16;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x200F), n.r[25] as u8);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x2C30)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x82)) as i16 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[11] as u32);
                n.r[1] = if (n.r[14] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027C968;
                } else {
                    cur_pc = 0x8027C964;
                }
            }
            0x8027C964 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x82), n.r[14] as u16);
                cur_pc = 0x8027C968;
            }
            0x8027C968 => {
                cyc += 11;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x80)) as i16 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2C2E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027C998;
                } else {
                    cur_pc = 0x8027C994;
                }
            }
            0x8027C994 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x80), n.r[25] as u16);
                cur_pc = 0x8027C998;
            }
            0x8027C998 => {
                cyc += 11;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x7E)) as i16 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x2C2C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C9C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027C9C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027c9c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027C9C4 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7E), n.r[13] as u16);
                cur_pc = 0x8027C9C8;
            }
            0x8027C9C8 => {
                cyc += 11;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x7C)) as i16 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x2C30)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027C9F8;
                } else {
                    cur_pc = 0x8027C9F4;
                }
            }
            0x8027C9F4 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u16);
                cur_pc = 0x8027C9F8;
            }
            0x8027C9F8 => {
                cyc += 11;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x7A)) as i16 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x2C2E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CA28;
                } else {
                    cur_pc = 0x8027CA24;
                }
            }
            0x8027CA24 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7A), n.r[9] as u16);
                cur_pc = 0x8027CA28;
            }
            0x8027CA28 => {
                cyc += 11;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x78)) as i16 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x2C2C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CA58; return;
                } else {
                    cur_pc = 0x8027CA54;
                }
            }
            0x8027CA54 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x78), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x8027CA58; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ca58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CA58 => {
                cyc += 11;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x82)) as i16 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x2C2A)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CA88;
                } else {
                    cur_pc = 0x8027CA84;
                }
            }
            0x8027CA84 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x82), n.r[24] as u16);
                cur_pc = 0x8027CA88;
            }
            0x8027CA88 => {
                cyc += 11;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x80)) as i16 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x2C28)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CAB8;
                } else {
                    cur_pc = 0x8027CAB4;
                }
            }
            0x8027CAB4 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x80), n.r[10] as u16);
                cur_pc = 0x8027CAB8;
            }
            0x8027CAB8 => {
                cyc += 11;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x7E)) as i16 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x2C26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CAE8; return;
                } else {
                    cur_pc = 0x8027CAE4;
                }
            }
            0x8027CAE4 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7E), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x8027CAE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027cae8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CAE8 => {
                cyc += 11;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x7C)) as i16 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x2C2A)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CB18;
                } else {
                    cur_pc = 0x8027CB14;
                }
            }
            0x8027CB14 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7C), n.r[11] as u16);
                cur_pc = 0x8027CB18;
            }
            0x8027CB18 => {
                cyc += 11;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x7A)) as i16 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x2C28)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CB48;
                } else {
                    cur_pc = 0x8027CB44;
                }
            }
            0x8027CB44 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7A), n.r[14] as u16);
                cur_pc = 0x8027CB48;
            }
            0x8027CB48 => {
                cyc += 11;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x78)) as i16 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2C26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CB78; return;
                } else {
                    cur_pc = 0x8027CB74;
                }
            }
            0x8027CB74 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x78), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x8027CB78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027cb78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CB78 => {
                cyc += 6;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x50u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = n.r[11] & 0xFFu64;
                let b_taken = n.r[13] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x98), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x8027CB94;
                } else {
                    cur_pc = 0x8027CB90;
                }
            }
            0x8027CB90 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x98), 0u64 as u8);
                cur_pc = 0x8027CB94;
            }
            0x8027CB94 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x99)) as u64;
                let b_taken = n.r[10] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C7A4; return;
                } else {
                    cur_pc = 0x8027CBA4;
                }
            }
            0x8027CBA4 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x6B)) as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CFC4; return;
                } else {
                    cur_pc = 0x8027CBB0;
                }
            }
            0x8027CBB0 => {
                cyc += 5;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x9A)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x99)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x98), n.r[15] as u8);
                let b_taken = n.r[15] == n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CFC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027CBC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027cbc4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CBC4 => {
                cyc += 33;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x2C24)) as i16 as i64 as u64;
                n.r[10] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x2000), n.r[9] as u16);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x2C22)) as i16 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x2002), n.r[8] as u16);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027CC44; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027cc44(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CC44 => {
                cyc += 33;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x2C20)) as i16 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x2004), n.r[12] as u16);
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x2C17)) as u64;
                n.r[15] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x200F), n.r[11] as u8);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[13] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x2C1E)) as i16 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[12] as u32);
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x2000), n.r[8] as u16);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027CCC4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ccc4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CCC4 => {
                cyc += 33;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2C1C)) as i16 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2002), n.r[25] as u16);
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x2C1A)) as i16 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x2004), n.r[15] as u16);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x2C17)) as u64;
                n.r[14] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027CD44; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027cd44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CD44 => {
                cyc += 16;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x200F), n.r[9] as u8);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2C24)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x82)) as i16 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[15] as u32);
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CD88;
                } else {
                    cur_pc = 0x8027CD84;
                }
            }
            0x8027CD84 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x82), n.r[25] as u16);
                cur_pc = 0x8027CD88;
            }
            0x8027CD88 => {
                cyc += 11;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x80)) as i16 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x2C22)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CDB8;
                } else {
                    cur_pc = 0x8027CDB4;
                }
            }
            0x8027CDB4 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x80), n.r[9] as u16);
                cur_pc = 0x8027CDB8;
            }
            0x8027CDB8 => {
                cyc += 11;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x7E)) as i16 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x2C20)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CDE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027CDE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027cde4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CDE4 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7E), n.r[24] as u16);
                cur_pc = 0x8027CDE8;
            }
            0x8027CDE8 => {
                cyc += 11;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x7C)) as i16 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x2C1E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CE18;
                } else {
                    cur_pc = 0x8027CE14;
                }
            }
            0x8027CE14 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7C), n.r[10] as u16);
                cur_pc = 0x8027CE18;
            }
            0x8027CE18 => {
                cyc += 11;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x7A)) as i16 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x2C1C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CE48;
                } else {
                    cur_pc = 0x8027CE44;
                }
            }
            0x8027CE44 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7A), n.r[13] as u16);
                cur_pc = 0x8027CE48;
            }
            0x8027CE48 => {
                cyc += 11;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x78)) as i16 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x2C1A)) as i16 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CE78; return;
                } else {
                    cur_pc = 0x8027CE74;
                }
            }
            0x8027CE74 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x78), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x8027CE78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ce78(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CE78 => {
                cyc += 11;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x82)) as i16 as i64 as u64;
                n.r[10] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x2C24)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CEA8;
                } else {
                    cur_pc = 0x8027CEA4;
                }
            }
            0x8027CEA4 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x82), n.r[11] as u16);
                cur_pc = 0x8027CEA8;
            }
            0x8027CEA8 => {
                cyc += 11;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x80)) as i16 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x2C22)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CED8;
                } else {
                    cur_pc = 0x8027CED4;
                }
            }
            0x8027CED4 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x80), n.r[12] as u16);
                cur_pc = 0x8027CED8;
            }
            0x8027CED8 => {
                cyc += 11;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x7E)) as i16 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_sub(0x2C20)) as i16 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CF08; return;
                } else {
                    cur_pc = 0x8027CF04;
                }
            }
            0x8027CF04 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7E), n.r[14] as u16);
                n.cycles = cyc; n.pc = 0x8027CF08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027cf08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CF08 => {
                cyc += 11;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x7C)) as i16 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x2C1E)) as i16 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CF38;
                } else {
                    cur_pc = 0x8027CF34;
                }
            }
            0x8027CF34 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7C), n.r[15] as u16);
                cur_pc = 0x8027CF38;
            }
            0x8027CF38 => {
                cyc += 11;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x7A)) as i16 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x2C1C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027CF68;
                } else {
                    cur_pc = 0x8027CF64;
                }
            }
            0x8027CF64 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x7A), n.r[25] as u16);
                cur_pc = 0x8027CF68;
            }
            0x8027CF68 => {
                cyc += 11;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x78)) as i16 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x2C1A)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CF98; return;
                } else {
                    cur_pc = 0x8027CF94;
                }
            }
            0x8027CF94 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x8027CF98; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027cf98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027CF98 => {
                cyc += 6;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x50u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFu64;
                let b_taken = n.r[24] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x98), n.r[15] as u8);
                if b_taken {
                    cur_pc = 0x8027CFB4;
                } else {
                    cur_pc = 0x8027CFB0;
                }
            }
            0x8027CFB0 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x98), 0u64 as u8);
                cur_pc = 0x8027CFB4;
            }
            0x8027CFB4 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x98)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x99)) as u64;
                let b_taken = n.r[12] != n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027CBC4; return;
                } else {
                    cur_pc = 0x8027CFC4;
                }
            }
            0x8027CFC4 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x6B)) as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x8027CFE4;
                } else {
                    cur_pc = 0x8027CFDC;
                }
            }
            0x8027CFDC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                if b_taken {
                    cur_pc = 0x8027CFF0;
                } else {
                    cur_pc = 0x8027CFE4;
                }
            }
            0x8027CFE4 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as i32) >> 1) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[13] as u32);
                cur_pc = 0x8027CFF0;
            }
            0x8027CFF0 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (41i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D0B8; return;
                } else {
                    cur_pc = 0x8027D000;
                }
            }
            0x8027D000 => {
                cyc += 14;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x7A)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x78)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x2000)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x82)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x80)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x7E)) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x7C)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF8027D038u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8027D350; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d038(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D038 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = 0x4700000u64;
                n.r[9] = n.r[9] | 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[8] = 0x2000000u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0x2000)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBE000000u64;
                n.r[15] = 0x140u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[10] as u32);
                cur_pc = 0x8027D0B8;
            }
            0x8027D0B8 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D2B0; return;
                } else {
                    cur_pc = 0x8027D0C8;
                }
            }
            0x8027D0C8 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (17i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D0E4; return;
                } else {
                    cur_pc = 0x8027D0D8;
                }
            }
            0x8027D0D8 => {
                cyc += 3;
                n.r[9] = 0x10u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x76), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D0EC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027D0E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d0e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D0E4 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x76), n.r[13] as u8);
                cur_pc = 0x8027D0EC;
            }
            0x8027D0EC => {
                cyc += 31;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x76)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[24] as u32);
                n.r[10] = n.r[25] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[15] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = n.r[9] & 0xFFFFu64;
                n.r[11] = n.r[14] | n.r[1];
                n.r[15] = n.r[11] | n.r[13];
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = 0x2000000u64;
                n.r[25] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x2000)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x76)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x77), 0u64 as u8);
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                cur_pc = 0x8027D164;
            }
            0x8027D164 => {
                cyc += 3;
                n.r[10] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x8027D16C;
            }
            0x8027D16C => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[24] as u32);
                let b_taken = (n.r[10] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D28C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027D178; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d178(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D178 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D264; return;
                } else {
                    cur_pc = 0x8027D188;
                }
            }
            0x8027D188 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = n.r[8] & 0xFFu64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[14] = n.r[10] & 0xFFu64;
                n.r[13] = ((n.r[25] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = n.r[11] & 0xFFu64;
                n.r[9] = n.r[13] | n.r[12];
                n.r[24] = n.r[9] | n.r[15];
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[14] as u32);
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                n.r[11] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027D208; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d208(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D208 => {
                cyc += 23;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[15] = n.r[9] & 0xFFu64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = n.r[25] & 0xFFu64;
                n.r[24] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1E)) as i32 as i64 as u64;
                n.r[8] = n.r[12] & 0xFFu64;
                n.r[13] = n.r[24] | n.r[14];
                n.r[9] = n.r[13] | n.r[8];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x77), n.r[12] as u8);
                if b_taken {
                    cur_pc = 0x8027D274;
                } else {
                    cur_pc = 0x8027D264;
                }
            }
            0x8027D264 => {
                cyc += 5;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x77), n.r[8] as u8);
                cur_pc = 0x8027D274;
            }
            0x8027D274 => {
                cyc += 6;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x76)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x77)) as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFE)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D178; return;
                } else {
                    cur_pc = 0x8027D28C;
                }
            }
            0x8027D28C => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x76)) as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D0C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027D2B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d2b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D2B0 => {
                cyc += 15;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[13] as u32);
                n.w32(n.r[25] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[14] as u32);
                cur_pc = 0x8027D2E8;
            }
            0x8027D2E8 => {
                cyc += 6;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[1] = 0x50u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0xFFu64;
                let b_taken = n.r[13] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x9B), n.r[12] as u8);
                if b_taken {
                    cur_pc = 0x8027D304;
                } else {
                    cur_pc = 0x8027D300;
                }
            }
            0x8027D300 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x9B), 0u64 as u8);
                cur_pc = 0x8027D304;
            }
            0x8027D304 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x97)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C660; return;
                } else {
                    cur_pc = 0x8027D310;
                }
            }
            0x8027D310 => {
                cyc += 16;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[9] as u32);
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[14] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d350(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D350 => {
                cyc += 33;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 16) as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16(n.r[25] as u32, n.r[4] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as i32) >> 16) as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x2), n.r[5] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x4), n.r[6] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[4] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027D3D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d3d0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D3D0 => {
                cyc += 33;
                n.r[15] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x2), n.r[11] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as i32) >> 16) as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x4), n.r[6] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[12] as u32);
                n.r[11] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16(n.r[11] as u32, n.r[7] as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2), n.r[5] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x4), n.r[6] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027D450; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d450(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D450 => {
                cyc += 33;
                n.w16(n.r[24] as u32, n.r[7] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x2), n.r[9] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x4), n.r[6] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[4] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x2), n.r[5] as u16);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x4), n.r[14] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027D4D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d4d0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D4D0 => {
                cyc += 33;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16(n.r[25] as u32, n.r[4] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x2), n.r[8] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[25] as u32).wrapping_add(0x4), n.r[9] as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16(n.r[12] as u32, n.r[7] as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x2), n.r[5] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027D550; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d550(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D550 => {
                cyc += 23;
                n.r[14] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16(n.r[9] as u32, n.r[7] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x12)) as i16 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_add(0x2), n.r[24] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x16)) as i16 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027D5AC => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x2370)) as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x236F)) as u64;
                cur_pc = 0x8027D5BC;
            }
            0x8027D5BC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8027D5D8;
                } else {
                    cur_pc = 0x8027D5CC;
                }
            }
            0x8027D5CC => {
                cyc += 3;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D5F4; return;
                } else {
                    cur_pc = 0x8027D5D8;
                }
            }
            0x8027D5D8 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x2370)) as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x236F)) as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x8027D5F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d5f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D5F4 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (71i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D7FC; return;
                } else {
                    cur_pc = 0x8027D604;
                }
            }
            0x8027D604 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x2370)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[24] as i64) > 0;
                if b_taken {
                    cur_pc = 0x8027D638;
                } else {
                    cur_pc = 0x8027D630;
                }
            }
            0x8027D630 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[15] as u32).wrapping_add(0x18), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x8027D664;
                } else {
                    cur_pc = 0x8027D638;
                }
            }
            0x8027D638 => {
                cyc += 12;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x2370)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x18), n.r[12] as u8);
                cur_pc = 0x8027D664;
            }
            0x8027D664 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x2370)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[15] as u32).wrapping_add(0x19)) as u64;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D698; return;
                } else {
                    cur_pc = 0x8027D690;
                }
            }
            0x8027D690 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[15] as u32).wrapping_add(0x19), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D6C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027D698; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d698(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D698 => {
                cyc += 12;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x2370)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[12] as u32).wrapping_add(0x19)) as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x19), n.r[13] as u8);
                cur_pc = 0x8027D6C4;
            }
            0x8027D6C4 => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x2370)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D7FC; return;
                } else {
                    cur_pc = 0x8027D6F0;
                }
            }
            0x8027D6F0 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x19)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D7FC; return;
                } else {
                    cur_pc = 0x8027D6FC;
                }
            }
            0x8027D6FC => {
                cyc += 5;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = n.r[11] & 0xFFu64;
                n.r[1] = 0x50u64;
                let b_taken = n.r[10] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0x3), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x8027D714;
                } else {
                    cur_pc = 0x8027D710;
                }
            }
            0x8027D710 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x3), 0u64 as u8);
                cur_pc = 0x8027D714;
            }
            0x8027D714 => {
                cyc += 10;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[8] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D744; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027D73C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d73c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D73C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[25] as u32).wrapping_add(0x18), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x8027D76C;
                } else {
                    cur_pc = 0x8027D744;
                }
            }
            0x8027D744 => {
                cyc += 11;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x18), n.r[13] as u8);
                cur_pc = 0x8027D76C;
            }
            0x8027D76C => {
                cyc += 10;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[25] as u32).wrapping_add(0x19)) as u64;
                let b_taken = (n.r[15] as i64) > 0;
                if b_taken {
                    cur_pc = 0x8027D79C;
                } else {
                    cur_pc = 0x8027D794;
                }
            }
            0x8027D794 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[25] as u32).wrapping_add(0x19), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D7C4; return;
                } else {
                    cur_pc = 0x8027D79C;
                }
            }
            0x8027D79C => {
                cyc += 11;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[13] as u32).wrapping_add(0x19)) as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[13] as u32).wrapping_add(0x19), n.r[12] as u8);
                n.cycles = cyc; n.pc = 0x8027D7C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d7c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D7C4 => {
                cyc += 10;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x3)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFD3D0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x8027D7FC;
                } else {
                    cur_pc = 0x8027D7EC;
                }
            }
            0x8027D7EC => {
                cyc += 3;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x19)) as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8027D7FC;
                } else {
                    cur_pc = 0x8027D7F8;
                }
            }
            0x8027D7F8 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_sub(0x2370), n.r[24] as u8);
                cur_pc = 0x8027D7FC;
            }
            0x8027D7FC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027D810 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[1] = if n.r[14] < 0x15u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D8E4; return;
                } else {
                    cur_pc = 0x8027D82C;
                }
            }
            0x8027D82C => {
                cyc += 6;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[1] as u32).wrapping_sub(0x3908)) as i32 as i64 as u64;
                let j_tgt = n.r[14] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027D844 => {
                cyc += 4;
                n.r[4] = 0x1u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8027D854u64;
                n.r[6] = 0x320000u64;
                n.cycles = cyc; n.pc = 0x8027DA10; return;
            }
            0x8027D854 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D8E4; return;
                } else {
                    cur_pc = 0x8027D85C;
                }
            }
            0x8027D85C => {
                cyc += 4;
                n.r[4] = 0x1u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8027D86Cu64;
                n.r[6] = 0xA00000u64;
                n.cycles = cyc; n.pc = 0x8027DA10; return;
            }
            0x8027D86C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D8E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027D874; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d874(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D874 => {
                cyc += 4;
                n.r[4] = 0x1u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8027D884u64;
                n.r[6] = 0x3C0000u64;
                n.cycles = cyc; n.pc = 0x8027DA10; return;
            }
            0x8027D884 => {
                cyc += 4;
                n.r[4] = 0x2u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8027D894u64;
                n.r[6] = 0x3C0000u64;
                n.cycles = cyc; n.pc = 0x8027DA10; return;
            }
            0x8027D894 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8027D8E4;
                } else {
                    cur_pc = 0x8027D89C;
                }
            }
            0x8027D89C => {
                cyc += 4;
                n.r[4] = 0x1u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8027D8ACu64;
                n.r[6] = 0x820000u64;
                n.cycles = cyc; n.pc = 0x8027DA10; return;
            }
            0x8027D8AC => {
                cyc += 4;
                n.r[4] = 0x2u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8027D8BCu64;
                n.r[6] = 0x820000u64;
                n.cycles = cyc; n.pc = 0x8027DA10; return;
            }
            0x8027D8BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8027D8E4;
                } else {
                    cur_pc = 0x8027D8C4;
                }
            }
            0x8027D8C4 => {
                cyc += 4;
                n.r[4] = 0x1u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8027D8D4u64;
                n.r[6] = 0x410000u64;
                n.cycles = cyc; n.pc = 0x8027DA10; return;
            }
            0x8027D8D4 => {
                cyc += 4;
                n.r[4] = 0x2u64;
                n.r[5] = 0x7u64;
                n.r[31] = 0xFFFFFFFF8027D8E4u64;
                n.r[6] = 0x410000u64;
                n.cycles = cyc; n.pc = 0x8027DA10; return;
            }
            0x8027D8E4 => {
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

pub fn f_8027d8f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D8F4 => {
                cyc += 30;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x3AE4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x38B0));
                n.fpu_w(33, 8, 6);
                n.fpu_mtc1(18, n.r[25] as u32);
                n.r[1] = 0x40340000u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_w(33, 6, 18);
                n.r[14] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.fpu_d(3, 10, 4, 8);
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(5, n.r[1] as u32);
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.fpu_d(3, 8, 6, 4);
                n.fpu_d(32, 16, 10, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                n.fpu_d(32, 10, 8, 0);
                let b_taken = n.r[1] == 0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x24));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D9F0; return;
                } else {
                    cur_pc = 0x8027D96C;
                }
            }
            0x8027D96C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8027D974u64;
                n.fpu_lwc1(12, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027d974(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027D974 => {
                cyc += 18;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_mtc1(6, n.r[10] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_s(7, 18, 16, 0);
                n.fpu_w(32, 4, 6);
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.fpu_s(2, 8, 18, 4);
                n.r[5] = n.r[9];
                n.fpu_s(13, 10, 8, 0);
                n.r[7] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF8027D9BCu64;
                n.cycles = cyc; n.pc = 0x802C1F30; return;
            }
            0x8027D9BC => {
                cyc += 13;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x2C));
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x3AE4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.fpu_s(0, 18, 16, 6);
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[14] as u32);
                let b_taken = n.r[1] != 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x24));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027D96C; return;
                } else {
                    cur_pc = 0x8027D9F0;
                }
            }
            0x8027D9F0 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x3AE4)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3AE4), n.r[10] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027da10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DA10 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[6] as u32);
                n.r[31] = 0xFFFFFFFF8027DA2Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C1EE0; return;
            }
            0x8027DA2C => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                cur_pc = 0x8027DA34;
            }
            0x8027DA34 => {
                cyc += 25;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x30), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027DA34; return; }
                    cur_pc = 0x8027DA34;
                } else {
                    cur_pc = 0x8027DA98;
                }
            }
            0x8027DA98 => {
                cyc += 4;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027DAA8u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027DB5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027daa8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DAA8 => {
                cyc += 12;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x38A8));
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[25] as u32);
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x64));
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                n.fpu_w(33, 8, 6);
                n.fpu_d(3, 10, 4, 8);
                n.fpu_d(32, 16, 10, 0);
                let b_taken = (n.r[13] as i64) <= 0;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x5C));
                if b_taken {
                    cur_pc = 0x8027DB4C;
                } else {
                    cur_pc = 0x8027DAD8;
                }
            }
            0x8027DAD8 => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x5C));
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[9] as u32);
                n.fpu_w(32, 6, 18);
                n.fpu_s(2, 12, 6, 4);
                n.r[31] = 0xFFFFFFFF8027DAFCu64;
                n.cycles = cyc; n.pc = 0x802D6320; return;
            }
            0x8027DAFC => {
                cyc += 14;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x64));
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.fpu_s(7, 10, 8, 0);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 10, 16);
                n.r[6] = 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 18, 0);
                n.r[7] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF8027DB34u64;
                n.cycles = cyc; n.pc = 0x802C1F30; return;
            }
            0x8027DB34 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027DAD8; return; }
                    cur_pc = 0x8027DAD8;
                } else {
                    cur_pc = 0x8027DB4C;
                }
            }
            0x8027DB4C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027db5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DB5C => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.fpu_mtc1(4, 0u32);
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                let b_taken = n.r[14] == n.r[15];
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x28));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027DD64; return;
                } else {
                    cur_pc = 0x8027DB90;
                }
            }
            0x8027DB90 => {
                cyc += 12;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFEu64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                let b_taken = n.r[8] == n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027DD24; return;
                } else {
                    cur_pc = 0x8027DBC0;
                }
            }
            0x8027DBC0 => {
                cyc += 2;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x8027DBD8;
                } else {
                    cur_pc = 0x8027DBC8;
                }
            }
            0x8027DBC8 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x49E8)) as i32 as i64 as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027DD24; return;
                } else {
                    cur_pc = 0x8027DBD8;
                }
            }
            0x8027DBD8 => {
                cyc += 14;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[13] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027DC10u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027E164; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027dc10(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DC10 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027DD24; return;
                } else {
                    cur_pc = 0x8027DC18;
                }
            }
            0x8027DC18 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027DD24; return;
                } else {
                    cur_pc = 0x8027DC48;
                }
            }
            0x8027DC48 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027DC5Cu64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027DD88; return;
            }
            0x8027DC5C => {
                cyc += 10;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(62, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x40000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027DCA0; return;
                } else {
                    cur_pc = 0x8027DC84;
                }
            }
            0x8027DC84 => {
                cyc += 7;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(2, 18, 8, 16);
                n.fpu_d(32, 4, 18, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027DCD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027DCA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027dca0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DCA0 => {
                cyc += 14;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 8, 10, 0);
                n.r[1] = 0x40000000u64;
                n.fpu_d(1, 16, 6, 8);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(2, 4, 16, 18);
                n.fpu_d(32, 10, 4, 0);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                cur_pc = 0x8027DCD4;
            }
            0x8027DCD4 => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027DCFCu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x44BC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027E228; return;
            }
            0x8027DCFC => {
                cyc += 9;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_s(2, 16, 6, 8);
                n.fpu_s(60, 0, 18, 16);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x24));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027DD24; return;
                } else {
                    cur_pc = 0x8027DD20;
                }
            }
            0x8027DD20 => {
                cyc += 2;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x28));
                n.cycles = cyc; n.pc = 0x8027DD24; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027dd24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DD24 => {
                cyc += 16;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x49D0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4460)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027DB90; return;
                } else {
                    cur_pc = 0x8027DD64;
                }
            }
            0x8027DD64 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[25] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 4);
                n.fpu_s(2, 0, 10, 6);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027DD88 => {
                cyc += 2;
                n.r[14] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027DD8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027dd8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DD8C => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[14] as u32);
                n.fpu_w(32, 10, 6);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x40));
                n.r[15] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_w(32, 18, 4);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x3C));
                n.r[24] = n.r32((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[24] as u32);
                n.fpu_w(32, 8, 16);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x38));
                n.r[25] = n.r32((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[25] as u32);
                n.fpu_w(32, 4, 6);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x34));
                n.r[9] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[11] as u32);
                n.fpu_w(32, 6, 16);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x30));
                n.r[13] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8027DE08;
            }
            0x8027DE08 => {
                cyc += 2;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027DE0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027de0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DE0C => {
                cyc += 32;
                n.fpu_mtc1(16, n.r[15] as u32);
                n.fpu_w(32, 16, 16);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x2C));
                n.r[25] = n.r32((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[6] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_swc1(10, n.r[29] as u32);
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[9] as u32);
                n.fpu_w(32, 10, 10);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r32((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[7] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[5] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_w(32, 18, 18);
                n.fpu_lwc1(16, n.r[29] as u32);
                n.fpu_swc1(10, n.r[29] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_s(1, 6, 4, 8);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_s(1, 18, 16, 10);
                cur_pc = 0x8027DE88;
            }
            0x8027DE88 => {
                cyc += 2;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.cycles = cyc; n.pc = 0x8027DE8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027de8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DE8C => {
                cyc += 32;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x7C));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(2, 4, 10, 8);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x74));
                n.fpu_s(2, 18, 16, 6);
                n.fpu_s(1, 4, 4, 18);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_s(2, 10, 18, 4);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_s(2, 6, 8, 16);
                n.fpu_s(0, 10, 10, 6);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x6C));
                n.fpu_s(0, 10, 10, 6);
                n.fpu_lwc1(6, n.r[29] as u32);
                n.fpu_swc1(4, n.r[29] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x5C));
                n.fpu_s(2, 10, 18, 6);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_s(2, 16, 8, 4);
                n.fpu_s(0, 10, 10, 16);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x6C));
                cur_pc = 0x8027DF08;
            }
            0x8027DF08 => {
                cyc += 2;
                n.fpu_s(0, 10, 10, 16);
                n.cycles = cyc; n.pc = 0x8027DF0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027df0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DF0C => {
                cyc += 32;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x58));
                n.fpu_s(1, 10, 4, 16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x78));
                n.fpu_lwc1(10, n.r[29] as u32);
                n.fpu_s(1, 18, 10, 6);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_s(2, 18, 6, 16);
                n.fpu_s(2, 6, 10, 4);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x78));
                n.fpu_s(1, 16, 18, 6);
                n.fpu_s(2, 18, 10, 4);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_s(2, 10, 6, 16);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(0, 4, 18, 10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x78));
                n.fpu_s(0, 16, 4, 6);
                n.fpu_s(2, 4, 18, 10);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x70));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x64));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_s(2, 18, 6, 16);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x68));
                n.fpu_s(0, 10, 4, 18);
                cur_pc = 0x8027DF88;
            }
            0x8027DF88 => {
                cyc += 2;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x70));
                n.cycles = cyc; n.pc = 0x8027DF8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027df8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027DF8C => {
                cyc += 14;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_s(0, 16, 10, 6);
                n.fpu_s(2, 10, 4, 18);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x78));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x60));
                n.fpu_s(2, 16, 6, 8);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(1, 4, 10, 16);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(60, 0, 18, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027DFE0;
                } else {
                    cur_pc = 0x8027DFC4;
                }
            }
            0x8027DFC4 => {
                cyc += 7;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x54));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(7, 10, 8, 0);
                n.fpu_s(3, 4, 10, 16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x50));
                if b_taken {
                    cur_pc = 0x8027DFF4;
                } else {
                    cur_pc = 0x8027DFE0;
                }
            }
            0x8027DFE0 => {
                cyc += 6;
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_s(3, 8, 18, 6);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x50));
                cur_pc = 0x8027DFF4;
            }
            0x8027DFF4 => {
                cyc += 8;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x38));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x40));
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(1, 4, 10, 16);
                n.fpu_s(62, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027E01C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027E014; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

