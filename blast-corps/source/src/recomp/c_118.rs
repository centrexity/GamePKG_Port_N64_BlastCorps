// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802D287C {
            if v_pc < 0x802D2478 {
                if v_pc < 0x802D21F4 {
                    if v_pc >= 0x802D200C && v_pc <= 0x802D20A0 { f_802d200c(n); }
                    else                     if v_pc >= 0x802D20B4 && v_pc <= 0x802D2144 { f_802d20b4(n); }
                    else                     if v_pc >= 0x802D2158 && v_pc <= 0x802D21E8 { f_802d2158(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x802D21F4 && v_pc <= 0x802D227C { f_802d21f4(n); }
                    else                     if v_pc >= 0x802D22A4 && v_pc <= 0x802D2338 { f_802d22a4(n); }
                    else                     if v_pc >= 0x802D2348 && v_pc <= 0x802D23C0 { f_802d2348(n); }
                    else                     if v_pc >= 0x802D23CC && v_pc <= 0x802D2470 { f_802d23cc(n); }
                    else { n.on_uncompiled(); return; }
                }
            } else {
                if v_pc < 0x802D25F0 {
                    if v_pc >= 0x802D2478 && v_pc <= 0x802D2514 { f_802d2478(n); }
                    else                     if v_pc >= 0x802D2524 && v_pc <= 0x802D2550 { f_802d2524(n); }
                    else                     if v_pc >= 0x802D2570 && v_pc <= 0x802D2570 { f_802d2570(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x802D25F0 && v_pc <= 0x802D267C { f_802d25f0(n); }
                    else                     if v_pc >= 0x802D2690 && v_pc <= 0x802D271C { f_802d2690(n); }
                    else                     if v_pc >= 0x802D2730 && v_pc <= 0x802D27AC { f_802d2730(n); }
                    else                     if v_pc >= 0x802D27D4 && v_pc <= 0x802D2868 { f_802d27d4(n); }
                    else { n.on_uncompiled(); return; }
                }
            }
        } else {
            if v_pc < 0x802D2CA0 {
                if v_pc < 0x802D2A58 {
                    if v_pc >= 0x802D287C && v_pc <= 0x802D28F8 { f_802d287c(n); }
                    else                     if v_pc >= 0x802D291C && v_pc <= 0x802D2990 { f_802d291c(n); }
                    else                     if v_pc >= 0x802D29B8 && v_pc <= 0x802D2A48 { f_802d29b8(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x802D2A58 && v_pc <= 0x802D2AF4 { f_802d2a58(n); }
                    else                     if v_pc >= 0x802D2B04 && v_pc <= 0x802D2B88 { f_802d2b04(n); }
                    else                     if v_pc >= 0x802D2B98 && v_pc <= 0x802D2C28 { f_802d2b98(n); }
                    else                     if v_pc >= 0x802D2C38 && v_pc <= 0x802D2C8C { f_802d2c38(n); }
                    else { n.on_uncompiled(); return; }
                }
            } else {
                if v_pc < 0x802D2F00 {
                    if v_pc >= 0x802D2CA0 && v_pc <= 0x802D2D40 { f_802d2ca0(n); }
                    else                     if v_pc >= 0x802D2D48 && v_pc <= 0x802D2DD8 { f_802d2d48(n); }
                    else                     if v_pc >= 0x802D2DEC && v_pc <= 0x802D2E6C { f_802d2dec(n); }
                    else                     if v_pc >= 0x802D2E7C && v_pc <= 0x802D2EF4 { f_802d2e7c(n); }
                    else { n.on_uncompiled(); return; }
                } else {
                    if v_pc >= 0x802D2F00 && v_pc <= 0x802D2F8C { f_802d2f00(n); }
                    else                     if v_pc >= 0x802D2FA4 && v_pc <= 0x802D2FE8 { f_802d2fa4(n); }
                    else                     if v_pc >= 0x802D2FF8 && v_pc <= 0x802D3084 { f_802d2ff8(n); }
                    else                     if v_pc >= 0x802D3090 && v_pc <= 0x802D3EB0 { f_802d3090(n); }
                    else { n.on_uncompiled(); return; }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802D200C || nxt > 0x802D3EB0 { return; }
    }
}

pub fn f_802d200c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D200C => {
                cyc += 6;
                n.r[21] = 0x118u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[21] as u16);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2024u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D2024 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D2030;
                }
            }
            0x802D2030 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D2038u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802D2038 => {
                cyc += 3;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[3] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802D204C;
                } else {
                    cur_pc = 0x802D2044;
                }
            }
            0x802D2044 => {
                cyc += 3;
                n.r[3] = 0x3Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                cur_pc = 0x802D204C;
            }
            0x802D204C => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D2068u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D2068 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2078u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D2078 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802D208Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D208C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D20A0u64;
                n.r[3] = 0x32u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D20A0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D20B4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d20b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D20B4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D20C8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D20C8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D20DCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D20DC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D20E4u64;
                n.cycles = cyc; n.pc = 0x802794A4; return;
            }
            0x802D20E4 => {
                cyc += 3;
                n.r[21] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D20F0;
                }
            }
            0x802D20F0 => {
                cyc += 12;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.fpu_mtc1(2, 0u32);
                n.r[21] = 0x3u64;
                n.r[3] = ((n.r[3] as i32) >> 1) as i64 as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[3] = 0x0u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802D2120u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D2120 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802D2134u64;
                n.r[3] = 0x3u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D2134 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2144u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D2144 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D2158u64;
                n.r[3] = 0x21u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2158(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2158 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D216Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D216C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D2180u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D2180 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D2194u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D2194 => {
                cyc += 4;
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D21A4;
                }
            }
            0x802D21A4 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7844)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802D21D0;
                } else {
                    cur_pc = 0x802D21B4;
                }
            }
            0x802D21B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D21BCu64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802D21BC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x4Bu64;
                n.r[31] = 0xFFFFFFFF802D21D0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802D21D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D21D8u64;
                n.cycles = cyc; n.pc = 0x802BCC10; return;
            }
            0x802D21D8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D21E8u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D21E8 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D21F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d21f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D21F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D21FCu64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802794A4; return;
            }
            0x802D21FC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802D2210u64;
                n.r[3] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D2210 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802D2224u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D2224 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802D2238u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D2238 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802D224Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D224C => {
                cyc += 3;
                n.r[21] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D2258;
                }
            }
            0x802D2258 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D2260u64;
                n.cycles = cyc; n.pc = 0x802BCC10; return;
            }
            0x802D2260 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2270u64;
                n.r[2] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D2270 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D227C;
                }
            }
            0x802D227C => {
                cyc += 10;
                n.fpu_mtc1(2, 0u32);
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), n.r[3] as u8);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[3] = 0x0u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D22A4u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d22a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D22A4 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D22BCu64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D22BC => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D22D4u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D22D4 => {
                cyc += 3;
                n.r[21] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                if b_taken {
                    cur_pc = 0x802D22E0;
                } else {
                    cur_pc = 0x802D22E0;
                }
            }
            0x802D22E0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D22F4 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC984)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D2338;
                } else {
                    cur_pc = 0x802D2324;
                }
            }
            0x802D2324 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC988)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2348; return;
                } else {
                    cur_pc = 0x802D2338;
                }
            }
            0x802D2338 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC98C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D2348; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2348(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2348 => {
                cyc += 13;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFC97C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFC980)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (4096i64) { 1 } else { 0 };
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D2380;
                } else {
                    cur_pc = 0x802D237C;
                }
            }
            0x802D237C => {
                cyc += 2;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802D2380;
            }
            0x802D2380 => {
                cyc += 7;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.w16(n.r[23] as u32, 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x4), 0u64 as u16);
                n.r[31] = 0xFFFFFFFF802D239Cu64;
                n.r[23] = 0x2134u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802D239C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802D23C0;
                } else {
                    cur_pc = 0x802D23B0;
                }
            }
            0x802D23B0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFC988)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D23CC; return;
                } else {
                    cur_pc = 0x802D23C0;
                }
            }
            0x802D23C0 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFC98C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D23CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d23cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D23CC => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC984)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC97C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC980)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x10u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2414u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802D2414 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC984)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2434u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802D2434 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D2444 => {
                cyc += 2;
                n.r[14] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                cur_pc = 0x802D2448;
            }
            0x802D2448 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[14] == 0u64;
                n.r[19] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D248C; return;
                } else {
                    cur_pc = 0x802D2458;
                }
            }
            0x802D2458 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2488; return;
                } else {
                    cur_pc = 0x802D2468;
                }
            }
            0x802D2468 => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2488; return;
                } else {
                    cur_pc = 0x802D2470;
                }
            }
            0x802D2470 => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2488; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D2478; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2478(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2478 => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802D2488;
                } else {
                    cur_pc = 0x802D2480;
                }
            }
            0x802D2480 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[19] = 0x6Eu64;
                if b_taken {
                    cur_pc = 0x802D248C;
                } else {
                    cur_pc = 0x802D2488;
                }
            }
            0x802D2488 => {
                cyc += 2;
                n.r[19] = 0x5u64;
                cur_pc = 0x802D248C;
            }
            0x802D248C => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D249C => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF0)) as i32 as i64 as u64;
                n.r[1] = 0x40800000u64;
                n.fpu_lwc1(0, n.r[2] as u32);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBBF4)) as i32 as i64 as u64;
                n.fpu_s(2, 0, 0, 2);
                n.r[3] = 0x28u64;
                n.fpu_swc1(0, n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.r[3] = 0x3u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D24F8 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC8D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2514u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC7DC; return;
            }
            0x802D2514 => {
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

pub fn f_802d2524(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2524 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC8D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2540u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC85C; return;
            }
            0x802D2540 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D2550 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.cop0_w32(11, n.r[4] as u32, cyc);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2570(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2570 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFCD54)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCD58)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCD5C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFCD58)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFCD5C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFDu64;
                n.r[31] = 0xFFFFFFFF802D25F0u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d25f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D25F0 => {
                cyc += 33;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFCCA0)) as i32 as i64 as u64;
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x328E), 0u64 as u8);
                n.w8((n.r[1] as u32).wrapping_sub(0x328D), 0u64 as u8);
                n.w8((n.r[1] as u32).wrapping_sub(0x328C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x328A), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3289), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3286), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3288), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3287), 0u64 as u8);
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFCD54)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFCD58)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFCD5C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                cur_pc = 0x802D2670;
            }
            0x802D2670 => {
                cyc += 3;
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802D267Cu64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802D267C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D2690u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2690(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2690 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D26A4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D26A4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D26B8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D26B8 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D26D0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802D26D0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D26E4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D26E4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802D26F8u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802D26F8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2708u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802D2708 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D271Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D271C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802D2730u64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2730(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2730 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_sub(0x328B)) as u64;
                n.fpu_mtc1(0, 0u32);
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802D2754;
                } else {
                    cur_pc = 0x802D2748;
                }
            }
            0x802D2748 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802D2774;
                } else {
                    cur_pc = 0x802D2750;
                }
            }
            0x802D2750 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802D2750); return;
            }
            0x802D2754 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D276Cu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D276C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D27D4; return;
                } else {
                    cur_pc = 0x802D2774;
                }
            }
            0x802D2774 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802D2788;
            }
            0x802D2788 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x6Au64;
                n.r[31] = 0xFFFFFFFF802D279Cu64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFCD64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802D279C => {
                cyc += 4;
                n.r[4] = n.r[2];
                n.r[5] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802D27ACu64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            0x802D27AC => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D27D4u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d27d4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D27D4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802D27E8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D27E8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802D27FCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D27FC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802D2810u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D2810 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802D2824u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D2824 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D2838u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D2838 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D284Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D284C => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D2868u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D2868 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D287Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d287c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D287C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D2890u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D2890 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0xFDu64;
                n.r[5] = 0x78u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802D28A8u64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802D28A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D28B0u64;
                n.cycles = cyc; n.pc = 0x80268F54; return;
            }
            0x802D28B0 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D28C0u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802D291C; return;
            }
            0x802D28C0 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFCD54)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCD5C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFCD58)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D28F8u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802D28F8 => {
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d291c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D291C => {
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
                cur_pc = 0x802D294C;
            }
            0x802D294C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802D2974u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFCCA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D2A40; return;
            }
            0x802D2974 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802D2990;
                } else {
                    cur_pc = 0x802D2980;
                }
            }
            0x802D2980 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D2988u64;
                n.cycles = cyc; n.pc = 0x802D2A74; return;
            }
            0x802D2988 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D2990u64;
                n.cycles = cyc; n.pc = 0x802D2C20; return;
            }
            0x802D2990 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCD58)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFCD5C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D29D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D29B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d29b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D29B8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802D29CCu64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802D29CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D29E8;
                } else {
                    cur_pc = 0x802D29D4;
                }
            }
            0x802D29D4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802D29E8u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802D29E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D29F0u64;
                n.cycles = cyc; n.pc = 0x802D2FA4; return;
            }
            0x802D29F0 => {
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
            0x802D2A40 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                cur_pc = 0x802D2A48;
            }
            0x802D2A48 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802D2A58u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.cycles = cyc; n.pc = 0x80269258; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2a58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2A58 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D2A74 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x329C)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[3]);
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
                cur_pc = 0x802D2AF4;
            }
            0x802D2AF4 => {
                cyc += 4;
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                let b_taken = n.r[4] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2B98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D2B04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2b04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2B04 => {
                cyc += 23;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x43F8)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x43FC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4400)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFCD48)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[16] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFCD4C)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFCD50)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as i32) >> 11) as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as i32) >> 11) as i64 as u64;
                n.r[13] = ((n.r[13] as i32) >> 11) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2B60u64;
                n.r[21] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802D2B60 => {
                cyc += 3;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFCE00)) as i32 as i64 as u64;
                let b_taken = (n.r[17] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D2B70;
                } else {
                    cur_pc = 0x802D2B6C;
                }
            }
            0x802D2B6C => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x802D2B70;
            }
            0x802D2B70 => {
                cyc += 5;
                n.r[6] = 0x7FFFu64;
                n.r[17] = ((n.r[17] as i32) >> 2) as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[6] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D2B88;
                } else {
                    cur_pc = 0x802D2B84;
                }
            }
            0x802D2B84 => {
                cyc += 2;
                n.r[6] = 0u64;
                cur_pc = 0x802D2B88;
            }
            0x802D2B88 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x329C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D2B98u64;
                n.r[5] = 0x8u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2b98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2B98 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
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
                cur_pc = 0x802D2C18;
            }
            0x802D2C18 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D2C20 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x3290)) as u64;
                cur_pc = 0x802D2C28;
            }
            0x802D2C28 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                let b_taken = n.r[2] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2D48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D2C3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2c38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2C38 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                cur_pc = 0x802D2C3C;
            }
            0x802D2C3C => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x802D2C8C;
                } else {
                    cur_pc = 0x802D2C48;
                }
            }
            0x802D2C48 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0xBu64;
                if b_taken {
                    cur_pc = 0x802D2C70;
                } else {
                    cur_pc = 0x802D2C50;
                }
            }
            0x802D2C50 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0xCu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2CE4; return;
                } else {
                    cur_pc = 0x802D2C58;
                }
            }
            0x802D2C58 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0xDu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2D1C; return;
                } else {
                    cur_pc = 0x802D2C60;
                }
            }
            0x802D2C60 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2D40; return;
                } else {
                    cur_pc = 0x802D2C68;
                }
            }
            0x802D2C68 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2D48; return;
                } else {
                    cur_pc = 0x802D2C70;
                }
            }
            0x802D2C70 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x78u64;
                n.r[31] = 0xFFFFFFFF802D2C84u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802D2C84 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2D48; return;
                } else {
                    cur_pc = 0x802D2C8C;
                }
            }
            0x802D2C8C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D2CA0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2ca0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2CA0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D2CB4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D2CB4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC9A0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D2CC8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D2CC8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x66u64;
                n.r[31] = 0xFFFFFFFF802D2CDCu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802D2CDC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2D48; return;
                } else {
                    cur_pc = 0x802D2CE4;
                }
            }
            0x802D2CE4 => {
                cyc += 12;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3289), n.r[2] as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3286), n.r[2] as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3288), n.r[2] as u8);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x83u64;
                n.r[31] = 0xFFFFFFFF802D2D14u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802D2D14 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2D48; return;
                } else {
                    cur_pc = 0x802D2D1C;
                }
            }
            0x802D2D1C => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x7Fu64;
                n.r[31] = 0xFFFFFFFF802D2D34u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFCD64)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802D2D34 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80400000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3286), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2D48; return;
                } else {
                    cur_pc = 0x802D2D40;
                }
            }
            0x802D2D40 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3288), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802D2D48; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2d48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2D48 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x469C)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2E44; return;
                } else {
                    cur_pc = 0x802D2D58;
                }
            }
            0x802D2D58 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x328E)) as u64;
                n.r[16] = 0xFFFFFFFF80400000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x32A0)) as i32 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802D2DAC;
                } else {
                    cur_pc = 0x802D2D70;
                }
            }
            0x802D2D70 => {
                cyc += 3;
                n.r[2] = 0xFDu64;
                n.r[31] = 0xFFFFFFFF802D2D7Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            0x802D2D7C => {
                cyc += 4;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802D2DAC;
                } else {
                    cur_pc = 0x802D2D8C;
                }
            }
            0x802D2D8C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802D2DA0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802D2DA0 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x328E), n.r[2] as u8);
                cur_pc = 0x802D2DAC;
            }
            0x802D2DAC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x328D)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2DF8; return;
                } else {
                    cur_pc = 0x802D2DBC;
                }
            }
            0x802D2DBC => {
                cyc += 3;
                n.r[2] = 0xFDu64;
                n.r[31] = 0xFFFFFFFF802D2DC8u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            0x802D2DC8 => {
                cyc += 4;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2DF8; return;
                } else {
                    cur_pc = 0x802D2DD8;
                }
            }
            0x802D2DD8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802D2DECu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2dec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2DEC => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x328D), n.r[2] as u8);
                cur_pc = 0x802D2DF8;
            }
            0x802D2DF8 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_sub(0x328C)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802D2E44;
                } else {
                    cur_pc = 0x802D2E08;
                }
            }
            0x802D2E08 => {
                cyc += 3;
                n.r[2] = 0xFDu64;
                n.r[31] = 0xFFFFFFFF802D2E14u64;
                n.r[3] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802ABC88; return;
            }
            0x802D2E14 => {
                cyc += 4;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[16] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802D2E44;
                } else {
                    cur_pc = 0x802D2E24;
                }
            }
            0x802D2E24 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802D2E38u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802D2E38 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x328C), n.r[2] as u8);
                cur_pc = 0x802D2E44;
            }
            0x802D2E44 => {
                cyc += 4;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = n.r8((n.r[22] as u32).wrapping_sub(0x3286)) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    cur_pc = 0x802D2E6C;
                } else {
                    cur_pc = 0x802D2E54;
                }
            }
            0x802D2E54 => {
                cyc += 7;
                n.r[21] = 0x14u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x741C), n.r[21] as u8);
                n.r[21] = 0x190u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7418), n.r[21] as u32);
                cur_pc = 0x802D2E6C;
            }
            0x802D2E6C => {
                cyc += 4;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = n.r8((n.r[22] as u32).wrapping_sub(0x3288)) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2ED0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D2E7C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2e7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2E7C => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFCD79)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802D2E9C;
                } else {
                    cur_pc = 0x802D2E90;
                }
            }
            0x802D2E90 => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    cur_pc = 0x802D2ED0;
                } else {
                    cur_pc = 0x802D2E9C;
                }
            }
            0x802D2E9C => {
                cyc += 13;
                n.r[23] = 0x4u64;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x100000u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                n.r[9] = n.r[9] | 0x7AC0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x28E4)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xFDu64;
                n.r[12] = 0x4u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D2ED0u64;
                n.r[21] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802D2ED0 => {
                cyc += 4;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = n.r8((n.r[22] as u32).wrapping_sub(0x3289)) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2F8C; return;
                } else {
                    cur_pc = 0x802D2EE0;
                }
            }
            0x802D2EE0 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFCD76)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2F00; return;
                } else {
                    cur_pc = 0x802D2EF4;
                }
            }
            0x802D2EF4 => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2F8C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D2F00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2f00(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2F00 => {
                cyc += 13;
                n.r[23] = 0x4u64;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x50000u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                n.r[9] = n.r[9] | 0x3020u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3804)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xFDu64;
                n.r[12] = 0x4u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D2F34u64;
                n.r[21] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802D2F34 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x50000u64;
                n.r[9] = n.r[9] | 0x3020u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3804)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xFDu64;
                n.r[12] = 0x5u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D2F60u64;
                n.r[21] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802D2F60 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x50000u64;
                n.r[9] = n.r[9] | 0xCC60u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x3804)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xFDu64;
                n.r[12] = 0x6u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D2F8Cu64;
                n.r[21] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802D2F8C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2fa4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2FA4 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFCD54)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D2FE8;
                } else {
                    cur_pc = 0x802D2FD4;
                }
            }
            0x802D2FD4 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFCD58)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2FF8; return;
                } else {
                    cur_pc = 0x802D2FE8;
                }
            }
            0x802D2FE8 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFCD5C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D2FF8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d2ff8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D2FF8 => {
                cyc += 26;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x3296)) as u64;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFCD48)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFCD4C)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFCD50)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16(n.r[23] as u32, n.r[10] as u16);
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x3294)) as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[10] as u16);
                n.w16((n.r[1] as u32).wrapping_sub(0x3298), n.r[10] as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x3292)) as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x4), n.r[10] as u16);
                n.r[23] = 0x10000u64;
                n.r[31] = 0xFFFFFFFF802D3060u64;
                n.r[23] = n.r[23] | 0x1558u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802D3060 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802D3084;
                } else {
                    cur_pc = 0x802D3074;
                }
            }
            0x802D3074 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFCD58)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D3090; return;
                } else {
                    cur_pc = 0x802D3084;
                }
            }
            0x802D3084 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFCD5C)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D3090; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d3090(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D3090 => {
                cyc += 9;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFCD54)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFDu64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D30B4u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802D30B4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D30D0 => {
                cyc += 2;
                let j_tgt = 0u64 as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D3538 => {
                cyc += 2;
                let j_tgt = 0u64 as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D3540 => {
                cyc += 16;
                if n.r[16] >= 0x70Au64 { n.on_trap(0x802D3574); }
                n.cycles = cyc; n.pc = 0x802C0000; return;
            }
            0x802D36C0 => {
                cyc += 2;
                let j_tgt = 0u64 as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D393C => {
                cyc += 2;
                let j_tgt = 0u64 as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D3DD4 => {
                cyc += 2;
                let j_tgt = 0u64 as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D3EB0 => {
                cyc += 2;
                let j_tgt = 0u64 as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

