// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8025F044 {
            if v_pc < 0x8025E7A8 {
                if v_pc < 0x8025E3A4 {
                    if v_pc < 0x8025E16C {
                        if v_pc >= 0x8025E000 && v_pc <= 0x8025E07C { f_8025e000(n); }
                        else                         if v_pc >= 0x8025E080 && v_pc <= 0x8025E100 { f_8025e080(n); }
                        else                         if v_pc >= 0x8025E104 && v_pc <= 0x8025E104 { f_8025e104(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025E16C && v_pc <= 0x8025E16C { f_8025e16c(n); }
                        else                         if v_pc >= 0x8025E1E0 && v_pc <= 0x8025E1E0 { f_8025e1e0(n); }
                        else                         if v_pc >= 0x8025E260 && v_pc <= 0x8025E304 { f_8025e260(n); }
                        else                         if v_pc >= 0x8025E30C && v_pc <= 0x8025E36C { f_8025e30c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025E544 {
                        if v_pc >= 0x8025E3A4 && v_pc <= 0x8025E420 { f_8025e3a4(n); }
                        else                         if v_pc >= 0x8025E434 && v_pc <= 0x8025E49C { f_8025e434(n); }
                        else                         if v_pc >= 0x8025E4AC && v_pc <= 0x8025E530 { f_8025e4ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025E544 && v_pc <= 0x8025E5DC { f_8025e544(n); }
                        else                         if v_pc >= 0x8025E5EC && v_pc <= 0x8025E65C { f_8025e5ec(n); }
                        else                         if v_pc >= 0x8025E67C && v_pc <= 0x8025E718 { f_8025e67c(n); }
                        else                         if v_pc >= 0x8025E720 && v_pc <= 0x8025E794 { f_8025e720(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8025EB80 {
                    if v_pc < 0x8025E954 {
                        if v_pc >= 0x8025E7A8 && v_pc <= 0x8025E840 { f_8025e7a8(n); }
                        else                         if v_pc >= 0x8025E848 && v_pc <= 0x8025E8F0 { f_8025e848(n); }
                        else                         if v_pc >= 0x8025E8F4 && v_pc <= 0x8025E948 { f_8025e8f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025E954 && v_pc <= 0x8025E9C8 { f_8025e954(n); }
                        else                         if v_pc >= 0x8025E9D4 && v_pc <= 0x8025EA48 { f_8025e9d4(n); }
                        else                         if v_pc >= 0x8025EA54 && v_pc <= 0x8025EAC8 { f_8025ea54(n); }
                        else                         if v_pc >= 0x8025EAD4 && v_pc <= 0x8025EB74 { f_8025ead4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025EDF0 {
                        if v_pc >= 0x8025EB80 && v_pc <= 0x8025EC18 { f_8025eb80(n); }
                        else                         if v_pc >= 0x8025EC28 && v_pc <= 0x8025ECB4 { f_8025ec28(n); }
                        else                         if v_pc >= 0x8025ECCC && v_pc <= 0x8025ED60 { f_8025eccc(n); }
                        else                         if v_pc >= 0x8025ED6C && v_pc <= 0x8025EDD0 { f_8025ed6c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025EDF0 && v_pc <= 0x8025EE50 { f_8025edf0(n); }
                        else                         if v_pc >= 0x8025EE90 && v_pc <= 0x8025EF08 { f_8025ee90(n); }
                        else                         if v_pc >= 0x8025EF28 && v_pc <= 0x8025EF64 { f_8025ef28(n); }
                        else                         if v_pc >= 0x8025EFA0 && v_pc <= 0x8025F028 { f_8025efa0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8025F880 {
                if v_pc < 0x8025F468 {
                    if v_pc < 0x8025F210 {
                        if v_pc >= 0x8025F044 && v_pc <= 0x8025F0C8 { f_8025f044(n); }
                        else                         if v_pc >= 0x8025F0F0 && v_pc <= 0x8025F164 { f_8025f0f0(n); }
                        else                         if v_pc >= 0x8025F170 && v_pc <= 0x8025F208 { f_8025f170(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025F210 && v_pc <= 0x8025F280 { f_8025f210(n); }
                        else                         if v_pc >= 0x8025F294 && v_pc <= 0x8025F320 { f_8025f294(n); }
                        else                         if v_pc >= 0x8025F32C && v_pc <= 0x8025F3AC { f_8025f32c(n); }
                        else                         if v_pc >= 0x8025F3D8 && v_pc <= 0x8025F460 { f_8025f3d8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025F604 {
                        if v_pc >= 0x8025F468 && v_pc <= 0x8025F494 { f_8025f468(n); }
                        else                         if v_pc >= 0x8025F514 && v_pc <= 0x8025F570 { f_8025f514(n); }
                        else                         if v_pc >= 0x8025F578 && v_pc <= 0x8025F5F8 { f_8025f578(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025F604 && v_pc <= 0x8025F68C { f_8025f604(n); }
                        else                         if v_pc >= 0x8025F694 && v_pc <= 0x8025F730 { f_8025f694(n); }
                        else                         if v_pc >= 0x8025F738 && v_pc <= 0x8025F7B8 { f_8025f738(n); }
                        else                         if v_pc >= 0x8025F7CC && v_pc <= 0x8025F874 { f_8025f7cc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8025FC14 {
                    if v_pc < 0x8025FA54 {
                        if v_pc >= 0x8025F880 && v_pc <= 0x8025F92C { f_8025f880(n); }
                        else                         if v_pc >= 0x8025F934 && v_pc <= 0x8025F98C { f_8025f934(n); }
                        else                         if v_pc >= 0x8025F9B0 && v_pc <= 0x8025FA48 { f_8025f9b0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025FA54 && v_pc <= 0x8025FA9C { f_8025fa54(n); }
                        else                         if v_pc >= 0x8025FAC0 && v_pc <= 0x8025FB48 { f_8025fac0(n); }
                        else                         if v_pc >= 0x8025FB50 && v_pc <= 0x8025FBD0 { f_8025fb50(n); }
                        else                         if v_pc >= 0x8025FBDC && v_pc <= 0x8025FC00 { f_8025fbdc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8025FD9C {
                        if v_pc >= 0x8025FC14 && v_pc <= 0x8025FC14 { f_8025fc14(n); }
                        else                         if v_pc >= 0x8025FC94 && v_pc <= 0x8025FCD0 { f_8025fc94(n); }
                        else                         if v_pc >= 0x8025FCD8 && v_pc <= 0x8025FD58 { f_8025fcd8(n); }
                        else                         if v_pc >= 0x8025FD64 && v_pc <= 0x8025FD88 { f_8025fd64(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8025FD9C && v_pc <= 0x8025FE24 { f_8025fd9c(n); }
                        else                         if v_pc >= 0x8025FE2C && v_pc <= 0x8025FEAC { f_8025fe2c(n); }
                        else                         if v_pc >= 0x8025FEB8 && v_pc <= 0x8025FF5C { f_8025feb8(n); }
                        else                         if v_pc >= 0x8025FF64 && v_pc <= 0x8025FFF4 { f_8025ff64(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8025E000 || nxt > 0x8025FFF4 { return; }
    }
}

pub fn f_8025e000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E000 => {
                cyc += 5;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xB6)) as i16 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x3F)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8025E01C;
                } else {
                    cur_pc = 0x8025E014;
                }
            }
            0x8025E014 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r[11];
                if b_taken {
                    cur_pc = 0x8025E020;
                } else {
                    cur_pc = 0x8025E01C;
                }
            }
            0x8025E01C => {
                cyc += 2;
                n.r[7] = 0u64;
                cur_pc = 0x8025E020;
            }
            0x8025E020 => {
                cyc += 14;
                n.r[15] = n.r[8] & 0xFFFu64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[12] = n.r[10] | n.r[1];
                n.r[14] = n.r[7] & 0xFFFu64;
                n.r[13] = n.r[14] | n.r[12];
                n.w32(n.r[24] as u32, n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8025E060;
                } else {
                    cur_pc = 0x8025E058;
                }
            }
            0x8025E058 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[15];
                if b_taken {
                    cur_pc = 0x8025E064;
                } else {
                    cur_pc = 0x8025E060;
                }
            }
            0x8025E060 => {
                cyc += 2;
                n.r[8] = 0u64;
                cur_pc = 0x8025E064;
            }
            0x8025E064 => {
                cyc += 4;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0xB6)) as i16 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8025E07C;
                } else {
                    cur_pc = 0x8025E074;
                }
            }
            0x8025E074 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E080; return;
                } else {
                    cur_pc = 0x8025E07C;
                }
            }
            0x8025E07C => {
                cyc += 2;
                n.r[7] = 0u64;
                n.cycles = cyc; n.pc = 0x8025E080; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e080(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E080 => {
                cyc += 21;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[13] = n.r[8] & 0xFFFu64;
                n.r[24] = ((n.r[13] as u32) << 12) as i32 as i64 as u64;
                n.r[12] = n.r[7] & 0xFFFu64;
                n.r[25] = n.r[12] | n.r[24];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[15] as u32);
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 10) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8025E0DC;
                } else {
                    cur_pc = 0x8025E0D4;
                }
            }
            0x8025E0D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[11];
                if b_taken {
                    cur_pc = 0x8025E0E0;
                } else {
                    cur_pc = 0x8025E0DC;
                }
            }
            0x8025E0DC => {
                cyc += 2;
                n.r[8] = 0u64;
                cur_pc = 0x8025E0E0;
            }
            0x8025E0E0 => {
                cyc += 6;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0xB6)) as i16 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32) << 10) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as i32) >> 7) as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8025E100;
                } else {
                    cur_pc = 0x8025E0F8;
                }
            }
            0x8025E0F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E104; return;
                } else {
                    cur_pc = 0x8025E100;
                }
            }
            0x8025E100 => {
                cyc += 2;
                n.r[7] = 0u64;
                n.cycles = cyc; n.pc = 0x8025E104; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e104(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E104 => {
                cyc += 26;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = (0u32.wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 5) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r[11] & 0xFFFFu64;
                n.r[10] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r[12] & 0xFFFFu64;
                n.r[14] = n.r[24] | n.r[10];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB2000000u64;
                n.r[15] = 0x4000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[25] as u32);
                n.w32(n.r[11] as u32, n.r[9] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0x400u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (272i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC0), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025DABC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025E16C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e16c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E16C => {
                cyc += 29;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFE7000000u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[12] as u32);
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x1301u64;
                n.r[13] = 0x80000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC4), n.r[24] as u32);
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as i32) >> 3) as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[24] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0xC4)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e1e0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E1E0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[25] = 0x1030000u64;
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.r[8] = 0x2000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[15] as u32);
                n.w32(n.r[15] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = 0x1010000u64;
                n.r[13] = n.r[13] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0x2000000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0x1020000u64;
                n.cycles = cyc; n.pc = 0x8025E260; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e260(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E260 => {
                cyc += 14;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[12] = 0x2000000u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8025E298u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x8024FC2C; return;
            }
            0x8025E298 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025E2A4u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8024FC2C; return;
            }
            0x8025E2A4 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025E2B0u64;
                n.r[5] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8024FC2C; return;
            }
            0x8025E2B0 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025E2CC => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x43D7)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E65C; return;
                } else {
                    cur_pc = 0x8025E2FC;
                }
            }
            0x8025E2FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E304u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x8025E304 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E65C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025E30C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e30c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E30C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x6BC0)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E514; return;
                } else {
                    cur_pc = 0x8025E31C;
                }
            }
            0x8025E31C => {
                cyc += 14;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[11] as u32) as u64;
                n.r[12] = n.r[16] ^ 0x20u64;
                n.r[12] = if n.r[12] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[12];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8025E364;
                } else {
                    cur_pc = 0x8025E354;
                }
            }
            0x8025E354 => {
                cyc += 5;
                n.r[16] = n.r8(n.r[11] as u32) as u64;
                n.r[13] = n.r[16] ^ 0x80u64;
                n.r[13] = if n.r[13] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[13];
                cur_pc = 0x8025E364;
            }
            0x8025E364 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E36Cu64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            0x8025E36C => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6BB8), 0u32);
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E3C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025E3A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e3a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E3A4 => {
                cyc += 6;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[13] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8025E3C4;
                } else {
                    cur_pc = 0x8025E3BC;
                }
            }
            0x8025E3BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8025E3C8;
                } else {
                    cur_pc = 0x8025E3C4;
                }
            }
            0x8025E3C4 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8025E3C8;
            }
            0x8025E3C8 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8025E420;
                } else {
                    cur_pc = 0x8025E3D0;
                }
            }
            0x8025E3D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E3D8u64;
                n.cycles = cyc; n.pc = 0x802609F0; return;
            }
            0x8025E3D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E3E0u64;
                n.cycles = cyc; n.pc = 0x80260A10; return;
            }
            0x8025E3E0 => {
                cyc += 10;
                n.r[14] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6BC2), n.r[14] as u16);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6BC4), 0u64 as u8);
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E4B8; return;
                } else {
                    cur_pc = 0x8025E408;
                }
            }
            0x8025E408 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E410u64;
                n.cycles = cyc; n.pc = 0x80260E2C; return;
            }
            0x8025E410 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6BC4), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E4B8; return;
                } else {
                    cur_pc = 0x8025E420;
                }
            }
            0x8025E420 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF802F0000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x28u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E444; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025E434; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e434(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E434 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x8025E46C;
                } else {
                    cur_pc = 0x8025E43C;
                }
            }
            0x8025E43C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8025E494;
                } else {
                    cur_pc = 0x8025E444;
                }
            }
            0x8025E444 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E44Cu64;
                n.cycles = cyc; n.pc = 0x80260A10; return;
            }
            0x8025E44C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E454u64;
                n.cycles = cyc; n.pc = 0x80260DFC; return;
            }
            0x8025E454 => {
                cyc += 6;
                n.r[10] = 0x1Eu64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6BC2), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6BC4), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E4B8; return;
                } else {
                    cur_pc = 0x8025E46C;
                }
            }
            0x8025E46C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E474u64;
                n.cycles = cyc; n.pc = 0x80260A10; return;
            }
            0x8025E474 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E47Cu64;
                n.r[4] = 0x25u64;
                n.cycles = cyc; n.pc = 0x80260EE0; return;
            }
            0x8025E47C => {
                cyc += 6;
                n.r[15] = 0x23u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x6BC2), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6BC4), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E4B8; return;
                } else {
                    cur_pc = 0x8025E494;
                }
            }
            0x8025E494 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E49Cu64;
                n.cycles = cyc; n.pc = 0x80260A10; return;
            }
            0x8025E49C => {
                cyc += 4;
                n.r[24] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025E4ACu64;
                n.w16((n.r[1] as u32).wrapping_add(0x6BC2), n.r[24] as u16);
                n.cycles = cyc; n.pc = 0x80260E2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e4ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E4AC => {
                cyc += 4;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6BC4), n.r[12] as u8);
                cur_pc = 0x8025E4B8;
            }
            0x8025E4B8 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_add(0x6BC2)) as u64;
                n.r[8] = n.r[4] | 0x8000u64;
                n.r[4] = n.r[8];
                n.r[11] = n.r[4] | 0x2000u64;
                n.r[31] = 0xFFFFFFFF8025E4D4u64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025E4D4 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0x6BC2)) as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E6), n.r[13] as u16);
                n.r[1] = 0x5u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025E514;
                } else {
                    cur_pc = 0x8025E4F4;
                }
            }
            0x8025E4F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E4FCu64;
                n.r[4] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8026205C; return;
            }
            0x8025E4FC => {
                cyc += 6;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = n.r[16];
                n.r[31] = 0xFFFFFFFF8025E514u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8025E514 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6BB8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D7)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = n.r[9] != 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6BC0), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E598; return;
                } else {
                    cur_pc = 0x8025E530;
                }
            }
            0x8025E530 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E65C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025E544; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e544(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E544 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x6BC2)) as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                let b_taken = n.r[15] != n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E65C; return;
                } else {
                    cur_pc = 0x8025E55C;
                }
            }
            0x8025E55C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025E570u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6BB8), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x80278318; return;
            }
            0x8025E570 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E578u64;
                n.r[4] = 0x3u64;
                n.cycles = cyc; n.pc = 0x8026205C; return;
            }
            0x8025E578 => {
                cyc += 6;
                n.r[16] = n.r[2];
                n.r[7] = n.r[16];
                n.r[4] = 0x2u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF8025E590u64;
                n.r[6] = 0x2u64;
                n.cycles = cyc; n.pc = 0x80277EDC; return;
            }
            0x8025E590 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E65C; return;
                } else {
                    cur_pc = 0x8025E598;
                }
            }
            0x8025E598 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF8025E5A4u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7734)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E10; return;
            }
            0x8025E5A4 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E63C; return;
                } else {
                    cur_pc = 0x8025E5AC;
                }
            }
            0x8025E5AC => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x6BC4)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8025E5DC;
                } else {
                    cur_pc = 0x8025E5BC;
                }
            }
            0x8025E5BC => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7740)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0x1E1u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E63C; return;
                } else {
                    cur_pc = 0x8025E5DC;
                }
            }
            0x8025E5DC => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x6BC4)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E65C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025E5EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e5ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E5EC => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0x81u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8025E608;
                } else {
                    cur_pc = 0x8025E600;
                }
            }
            0x8025E600 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8025E60C;
                } else {
                    cur_pc = 0x8025E608;
                }
            }
            0x8025E608 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8025E60C;
            }
            0x8025E60C => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[16] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x6BB8)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7330)) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8025E65C;
                } else {
                    cur_pc = 0x8025E63C;
                }
            }
            0x8025E63C => {
                cyc += 4;
                n.r[4] = 0x0u64;
                n.r[5] = 0x8000000u64;
                n.r[31] = 0xFFFFFFFF8025E64Cu64;
                n.r[6] = 0x3F400000u64;
                n.cycles = cyc; n.pc = 0x80275270; return;
            }
            0x8025E64C => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6BB8), 0u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6BC0), 0u64 as u8);
                cur_pc = 0x8025E65C;
            }
            0x8025E65C => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e67c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E67C => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x43D6)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[24] as u32);
                let b_taken = n.r[25] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025E6B8;
                }
            }
            0x8025E6B8 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x43D8)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E808; return;
                } else {
                    cur_pc = 0x8025E6C8;
                }
            }
            0x8025E6C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E6D0u64;
                n.cycles = cyc; n.pc = 0x802609D0; return;
            }
            0x8025E6D0 => {
                cyc += 14;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8F94)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r8(n.r[12] as u32) as u64;
                n.r[13] = n.r[16] ^ 0x20u64;
                n.r[13] = if n.r[13] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[13];
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x8025E718;
                } else {
                    cur_pc = 0x8025E708;
                }
            }
            0x8025E708 => {
                cyc += 5;
                n.r[16] = n.r8(n.r[12] as u32) as u64;
                n.r[14] = n.r[16] ^ 0x80u64;
                n.r[14] = if n.r[14] < 0x1u64 { 1 } else { 0 };
                n.r[16] = n.r[14];
                cur_pc = 0x8025E718;
            }
            0x8025E718 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E720u64;
                n.r[4] = n.r[16];
                n.cycles = cyc; n.pc = 0x802C1DD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e720(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E720 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF802F0000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x31u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x32u64;
                if b_taken {
                    cur_pc = 0x8025E744;
                } else {
                    cur_pc = 0x8025E734;
                }
            }
            0x8025E734 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x8025E76C;
                } else {
                    cur_pc = 0x8025E73C;
                }
            }
            0x8025E73C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8025E794;
                } else {
                    cur_pc = 0x8025E744;
                }
            }
            0x8025E744 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x31u64;
                n.r[31] = 0xFFFFFFFF8025E758u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8025E758 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF8025E764u64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x8025E764 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E7F4; return;
                } else {
                    cur_pc = 0x8025E76C;
                }
            }
            0x8025E76C => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E6), n.r[15] as u16);
                n.r[31] = 0xFFFFFFFF8025E780u64;
                n.r[4] = 0xA00Eu64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025E780 => {
                cyc += 3;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF8025E78Cu64;
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x8025E78C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E7F4; return;
                } else {
                    cur_pc = 0x8025E794;
                }
            }
            0x8025E794 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x31u64;
                n.r[31] = 0xFFFFFFFF8025E7A8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e7a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E7A8 => {
                cyc += 8;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025E7D8;
                } else {
                    cur_pc = 0x8025E7C8;
                }
            }
            0x8025E7C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E7D0u64;
                n.cycles = cyc; n.pc = 0x8026B10C; return;
            }
            0x8025E7D0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x8025E7E0;
                } else {
                    cur_pc = 0x8025E7D8;
                }
            }
            0x8025E7D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E7E0u64;
                n.r[4] = 0x4000u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8025E7E0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_mtc1(12, 0u32);
                n.r[31] = 0xFFFFFFFF8025E7F4u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E6), n.r[8] as u16);
                n.cycles = cyc; n.pc = 0x80261570; return;
            }
            0x8025E7F4 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6BB8), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6BC5), 0u64 as u8);
                cur_pc = 0x8025E808;
            }
            0x8025E808 => {
                cyc += 7;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6BB8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0xB4u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025E824;
                }
            }
            0x8025E824 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF802F0000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x31u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E848; return;
                } else {
                    cur_pc = 0x8025E838;
                }
            }
            0x8025E838 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E87C; return;
                } else {
                    cur_pc = 0x8025E840;
                }
            }
            0x8025E840 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E924; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025E848; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e848(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E848 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x6BC5)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025E858;
                }
            }
            0x8025E858 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x32u64;
                n.r[31] = 0xFFFFFFFF8025E86Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8025E86C => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6BC5), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025E87C;
                }
            }
            0x8025E87C => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025E890;
                }
            }
            0x8025E890 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025E898u64;
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x8025E898 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025E8A0;
                }
            }
            0x8025E8A0 => {
                cyc += 12;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[25] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8025E8F0;
                } else {
                    cur_pc = 0x8025E8D0;
                }
            }
            0x8025E8D0 => {
                cyc += 6;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[15] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8025E8F0;
                } else {
                    cur_pc = 0x8025E8E8;
                }
            }
            0x8025E8E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E8F4; return;
                } else {
                    cur_pc = 0x8025E8F0;
                }
            }
            0x8025E8F0 => {
                cyc += 2;
                n.r[16] = 0u64;
                n.cycles = cyc; n.pc = 0x8025E8F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e8f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E8F4 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8025E910;
                } else {
                    cur_pc = 0x8025E8FC;
                }
            }
            0x8025E8FC => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8025E908u64;
                n.r[5] = 0x8000000u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x8025E908 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025E910;
                }
            }
            0x8025E910 => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8025E91Cu64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x8025E91C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025E924;
                }
            }
            0x8025E924 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x6BC5)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025E954; return;
                } else {
                    cur_pc = 0x8025E934;
                }
            }
            0x8025E934 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x32u64;
                n.r[31] = 0xFFFFFFFF8025E948u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8025E948 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x6BC5), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x8025E954; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e954(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E954 => {
                cyc += 30;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = 0x1030000u64;
                n.r[25] = n.r[25] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[13] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[12] = 0x2000000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = 0x1020000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[13] = 0x2000000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1C0)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[13] = 0xFFFFFFFFB9000000u64;
                cur_pc = 0x8025E9C8;
            }
            0x8025E9C8 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025E9D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025e9d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025E9D4 => {
                cyc += 30;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = n.r[13] | 0x31Du64;
                n.r[8] = 0x500000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[8] = n.r[8] | 0x4340u64;
                n.r[15] = 0xFFFFFFFFFCFF0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = n.r[15] | 0xFFFFu64;
                n.r[9] = 0xFFFFFFFFFFFE0000u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = n.r[9] | 0x793Cu64;
                n.r[8] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[10] = 0x204u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                cur_pc = 0x8025EA48;
            }
            0x8025EA48 => {
                cyc += 4;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBB000000u64;
                n.cycles = cyc; n.pc = 0x8025EA54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ea54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025EA54 => {
                cyc += 30;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[25] as u32);
                n.w32(n.r[12] as u32, n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0x4300000u64;
                n.r[10] = n.r[10] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.w32(n.r[11] as u32, n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFA8B0)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x73)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                cur_pc = 0x8025EAC8;
            }
            0x8025EAC8 => {
                cyc += 4;
                n.r[24] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025EAD4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ead4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025EAD4 => {
                cyc += 30;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = 0xA14u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = 0x141Eu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[11] as u32);
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025EB4Cu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x802753C0; return;
            }
            0x8025EB4C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025EB54;
                }
            }
            0x8025EB54 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6BB8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFF4C)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0x5Au64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EC94; return;
                } else {
                    cur_pc = 0x8025EB74;
                }
            }
            0x8025EB74 => {
                cyc += 3;
                n.fpu_mtc1(4, n.r[8] as u32);
                let b_taken = (n.r[8] as i64) >= 0;
                n.fpu_w(33, 6, 4);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EB94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025EB80; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025eb80(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025EB80 => {
                cyc += 6;
                n.r[1] = 0x41F00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_d(0, 6, 6, 8);
                cur_pc = 0x8025EB94;
            }
            0x8025EB94 => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x6F68));
                n.r[10] = 0x1u64;
                n.fpu_d(2, 16, 6, 10);
                n.r[12] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_d(36, 18, 16, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    cur_pc = 0x8025EC18;
                } else {
                    cur_pc = 0x8025EBCC;
                }
            }
            0x8025EBCC => {
                cyc += 13;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[10] = 0x1u64;
                n.fpu_d(1, 18, 16, 18);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_d(36, 18, 18, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8025EC10;
                } else {
                    cur_pc = 0x8025EC00;
                }
            }
            0x8025EC00 => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(18);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[10] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EC28; return;
                } else {
                    cur_pc = 0x8025EC10;
                }
            }
            0x8025EC10 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EC28; return;
                } else {
                    cur_pc = 0x8025EC18;
                }
            }
            0x8025EC18 => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(18);
                let b_taken = (n.r[10] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025EC10; return; }
                    cur_pc = 0x8025EC10;
                } else {
                    n.cycles = cyc; n.pc = 0x8025EC28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ec28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025EC28 => {
                cyc += 4;
                n.fpu_ctc1(31, n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), 0u32);
                cur_pc = 0x8025EC34;
            }
            0x8025EC34 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                cur_pc = 0x8025EC38;
            }
            0x8025EC38 => {
                cyc += 16;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x73)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5744), n.r[14] as u8);
                n.r[1] = if n.r[10] < 0x4u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025EC38; return; }
                    cur_pc = 0x8025EC38;
                } else {
                    cur_pc = 0x8025EC78;
                }
            }
            0x8025EC78 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x4u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025EC34; return; }
                    cur_pc = 0x8025EC34;
                } else {
                    cur_pc = 0x8025EC8C;
                }
            }
            0x8025EC8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025EC94;
                }
            }
            0x8025EC94 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6BB8)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0xFFFFFEF2)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0x2Eu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025ED74; return;
                } else {
                    cur_pc = 0x8025ECB4;
                }
            }
            0x8025ECB4 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0x1000u64;
                let b_taken = n.r[14] != n.r[1];
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025ECF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025ECCC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025eccc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025ECCC => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8025ECF0;
                } else {
                    cur_pc = 0x8025ECD4;
                }
            }
            0x8025ECD4 => {
                cyc += 7;
                n.r[8] = 0x2000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[9] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025ECF0;
                }
            }
            0x8025ECF0 => {
                cyc += 12;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8025ED40;
                } else {
                    cur_pc = 0x8025ED20;
                }
            }
            0x8025ED20 => {
                cyc += 6;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[9] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8025ED40;
                } else {
                    cur_pc = 0x8025ED38;
                }
            }
            0x8025ED38 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8025ED44;
                } else {
                    cur_pc = 0x8025ED40;
                }
            }
            0x8025ED40 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8025ED44;
            }
            0x8025ED44 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8025ED60;
                } else {
                    cur_pc = 0x8025ED4C;
                }
            }
            0x8025ED4C => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8025ED58u64;
                n.r[5] = 0x8000000u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            0x8025ED58 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EDD0; return;
                } else {
                    cur_pc = 0x8025ED60;
                }
            }
            0x8025ED60 => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8025ED6Cu64;
                n.r[5] = 0x40u64;
                n.cycles = cyc; n.pc = 0x80275390; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ed6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025ED6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8025EDD0;
                } else {
                    cur_pc = 0x8025ED74;
                }
            }
            0x8025ED74 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), 0u32);
                cur_pc = 0x8025ED78;
            }
            0x8025ED78 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                cur_pc = 0x8025ED7C;
            }
            0x8025ED7C => {
                cyc += 16;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x73)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFu64;
                n.w8((n.r[1] as u32).wrapping_sub(0x5744), n.r[12] as u8);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x4u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025ED7C; return; }
                    cur_pc = 0x8025ED7C;
                } else {
                    cur_pc = 0x8025EDBC;
                }
            }
            0x8025EDBC => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0x4u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025ED78; return; }
                    cur_pc = 0x8025ED78;
                } else {
                    cur_pc = 0x8025EDD0;
                }
            }
            0x8025EDD0 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[25] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025edf0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025EDF0 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[24] as u32).wrapping_add(0x48), n.r[15] as u32);
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[8] = 0x80E8u64;
                n.r[4] = 0u64;
                n.w32((n.r[25] as u32).wrapping_add(0x40), 0u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[7] = 0x1u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 6) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025EE50u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x8025EE50 => {
                cyc += 16;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.w32((n.r[14] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025EE90u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ee90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025EE90 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025EEB0u64;
                n.r[6] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6E3C; return;
            }
            0x8025EEB0 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[9] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                n.w32((n.r[1] as u32).wrapping_sub(0x7318), n.r[10] as u32);
                n.r[13] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EF28; return;
                } else {
                    cur_pc = 0x8025EEE0;
                }
            }
            0x8025EEE0 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 6) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r[8];
                n.r[5] = ((n.r[8] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025EF08u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802D6EE0; return;
            }
            0x8025EF08 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[1] = if n.r[10] < n.r[12] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025EEE0; return; }
                    cur_pc = 0x8025EEE0;
                } else {
                    n.cycles = cyc; n.pc = 0x8025EF28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ef28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025EF28 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[14] = n.r16((n.r[13] as u32).wrapping_add(0x10)) as u64;
                n.r[6] = n.r32((n.r[13] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[7] = 0x2u64;
                n.r[31] = 0xFFFFFFFF8025EF48u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802D6B10; return;
            }
            0x8025EF48 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x6C28), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025EFA0; return;
                } else {
                    cur_pc = 0x8025EF64;
                }
            }
            0x8025EF64 => {
                cyc += 15;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = 0x7FFFu64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[15] as u16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x10)) as u64;
                n.r[1] = if n.r[13] < n.r[24] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025EF64; return; }
                    cur_pc = 0x8025EF64;
                } else {
                    n.cycles = cyc; n.pc = 0x8025EFA0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025efa0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025EFA0 => {
                cyc += 21;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x65C0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x38), n.r[25] as u32);
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80260000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFF044)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, 0u32);
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025EFF4u64;
                n.r[5] = n.r[12];
                n.cycles = cyc; n.pc = 0x802D6F70; return;
            }
            0x8025EFF4 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[14] = 0x20u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u16);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[13] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F014u64;
                n.r[4] = ((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x8025F014 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.r[4] = ((n.r[24] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F028u64;
                n.r[5] = ((n.r[24] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6DB0; return;
            }
            0x8025F028 => {
                cyc += 7;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7314)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x50), n.r[2] as u32);
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f044(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F044 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                cur_pc = 0x8025F058;
            }
            0x8025F058 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x20u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0x28)) as i16 as i64 as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x8025F090;
                } else {
                    cur_pc = 0x8025F06C;
                }
            }
            0x8025F06C => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = 0x20u64;
                n.w16((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u16);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[8] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F088u64;
                n.r[4] = ((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x8025F088 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8025F0A0;
                } else {
                    cur_pc = 0x8025F090;
                }
            }
            0x8025F090 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r[9];
                n.r[31] = 0xFFFFFFFF8025F0A0u64;
                n.r[5] = ((n.r[9] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025F0F0; return;
            }
            0x8025F0A0 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[10] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F0B0u64;
                n.r[5] = ((n.r[10] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6DB0; return;
            }
            0x8025F0B0 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x50), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8025F058; return; }
                    cur_pc = 0x8025F058;
                } else {
                    cur_pc = 0x8025F0C8;
                }
            }
            0x8025F0C8 => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x54), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r32((n.r[8] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f0f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F0F0 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB0), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x9C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), 0u32);
                cur_pc = 0x8025F11C;
            }
            0x8025F11C => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8025F14C;
                } else {
                    cur_pc = 0x8025F128;
                }
            }
            0x8025F128 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[24] as u32);
                n.r[8] = n.r16(n.r[25] as u32) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x78), n.r[8] as u16);
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[9] as u32);
                cur_pc = 0x8025F14C;
            }
            0x8025F14C => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[12] as u32);
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F1A8; return;
                } else {
                    cur_pc = 0x8025F164;
                }
            }
            0x8025F164 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x4A)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F170u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260210; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f170(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F170 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x7310)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF90A0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[24] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x4A)) as u64;
                n.r[7] = n.r16((n.r[29] as u32).wrapping_add(0x48)) as u64;
                n.r[31] = 0xFFFFFFFF8025F1A0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8025F1A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260048; return;
                } else {
                    cur_pc = 0x8025F1A8;
                }
            }
            0x8025F1A8 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[25] as u32);
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.r[16] = n.r16(n.r[11] as u32) as u64;
                n.r[1] = if (n.r[16] as i64) < (257i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x200u64;
                if b_taken {
                    cur_pc = 0x8025F1FC;
                } else {
                    cur_pc = 0x8025F1D4;
                }
            }
            0x8025F1D4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x400u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FF64; return;
                } else {
                    cur_pc = 0x8025F1DC;
                }
            }
            0x8025F1DC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x800u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F7B8; return;
                } else {
                    cur_pc = 0x8025F1E4;
                }
            }
            0x8025F1E4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FC00; return;
                } else {
                    cur_pc = 0x8025F1EC;
                }
            }
            0x8025F1EC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F7B8; return;
                } else {
                    cur_pc = 0x8025F1F4;
                }
            }
            0x8025F1F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFE8; return;
                } else {
                    cur_pc = 0x8025F1FC;
                }
            }
            0x8025F1FC => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (65i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F220; return;
                } else {
                    cur_pc = 0x8025F208;
                }
            }
            0x8025F208 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x100u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FF54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F210; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f210(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F210 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F9F8; return;
                } else {
                    cur_pc = 0x8025F218;
                }
            }
            0x8025F218 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFE8; return;
                } else {
                    cur_pc = 0x8025F220;
                }
            }
            0x8025F220 => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (17i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x8025F23C;
                } else {
                    cur_pc = 0x8025F22C;
                }
            }
            0x8025F22C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FD88; return;
                } else {
                    cur_pc = 0x8025F234;
                }
            }
            0x8025F234 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFE8; return;
                } else {
                    cur_pc = 0x8025F23C;
                }
            }
            0x8025F23C => {
                cyc += 4;
                n.r[12] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFE8; return;
                } else {
                    cur_pc = 0x8025F24C;
                }
            }
            0x8025F24C => {
                cyc += 6;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[1] as u32).wrapping_sub(0x6E54)) as i32 as i64 as u64;
                let j_tgt = n.r[12] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8025F264 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0x5u64;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x3F)) as u64;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x8025F280;
                } else {
                    cur_pc = 0x8025F278;
                }
            }
            0x8025F278 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260048; return;
                } else {
                    cur_pc = 0x8025F280;
                }
            }
            0x8025F280 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[24] = n.r8((n.r[14] as u32).wrapping_add(0x3F)) as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F2A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F294; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f294(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F294 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8025F2A0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF90F0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8025F2A0 => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xAA), 0u64 as u16);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[8] as u32).wrapping_add(0x36)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xAC), 0u64 as u8);
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.w16((n.r[29] as u32).wrapping_add(0xA8), n.r[25] as u16);
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x7310)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = if (n.r[9] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                n.r[12] = n.r[12] ^ 0x1u64;
                let b_taken = n.r[12] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[12] as u32);
                if b_taken {
                    cur_pc = 0x8025F2E4;
                } else {
                    cur_pc = 0x8025F2D4;
                }
            }
            0x8025F2D4 => {
                cyc += 4;
                n.r[13] = n.r8((n.r[8] as u32).wrapping_add(0x3E)) as u64;
                n.r[15] = n.r[13] & 0x50u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8025F300;
                } else {
                    cur_pc = 0x8025F2E4;
                }
            }
            0x8025F2E4 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F2FCu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D70A8; return;
            }
            0x8025F2FC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[2] as u32);
                cur_pc = 0x8025F300;
            }
            0x8025F300 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F468; return;
                } else {
                    cur_pc = 0x8025F30C;
                }
            }
            0x8025F30C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[25] as u32).wrapping_add(0x3E)) as u64;
                n.r[9] = n.r[10] & 0x52u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F32C; return;
                } else {
                    cur_pc = 0x8025F320;
                }
            }
            0x8025F320 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[25] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F364; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F32C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f32c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F32C => {
                cyc += 12;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = 0x4u64;
                n.r[6] = 0x8235u64;
                n.w8((n.r[8] as u32).wrapping_add(0x3F), n.r[12] as u8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[13] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F35Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x8025F35C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260048; return;
                } else {
                    cur_pc = 0x8025F364;
                }
            }
            0x8025F364 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F458; return;
                } else {
                    cur_pc = 0x8025F370;
                }
            }
            0x8025F370 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x731C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                cur_pc = 0x8025F37C;
            }
            0x8025F37C => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[9] as u32).wrapping_add(0x3E)) as u64;
                n.r[11] = n.r[25] & 0x52u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F3F4; return;
                } else {
                    cur_pc = 0x8025F390;
                }
            }
            0x8025F390 => {
                cyc += 3;
                n.r[12] = n.r[25] & 0x4u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F3F4; return;
                } else {
                    cur_pc = 0x8025F39C;
                }
            }
            0x8025F39C => {
                cyc += 4;
                n.r[8] = n.r8((n.r[9] as u32).wrapping_add(0x3F)) as u64;
                n.r[1] = 0x3u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F3F4; return;
                } else {
                    cur_pc = 0x8025F3AC;
                }
            }
            0x8025F3AC => {
                cyc += 11;
                n.r[15] = 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), 0u32);
                n.w16((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[9] as u32);
                n.r[14] = 0x3u64;
                n.w8((n.r[9] as u32).wrapping_add(0x3F), n.r[14] as u8);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[6] = 0x3E8u64;
                n.r[31] = 0xFFFFFFFF8025F3D8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f3d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F3D8 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0x3E8u64;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F3F4u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x8025F3F4 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x8025F414;
                } else {
                    cur_pc = 0x8025F408;
                }
            }
            0x8025F408 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F37C; return;
                } else {
                    cur_pc = 0x8025F414;
                }
            }
            0x8025F414 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8025F448;
                } else {
                    cur_pc = 0x8025F420;
                }
            }
            0x8025F420 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = 0x2u64;
                n.r[6] = 0x3E9u64;
                n.w32((n.r[15] as u32).wrapping_add(0x38), n.r[8] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F440u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x8025F440 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260048; return;
                } else {
                    cur_pc = 0x8025F448;
                }
            }
            0x8025F448 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025F450u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026005C; return;
            }
            0x8025F450 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260048; return;
                } else {
                    cur_pc = 0x8025F458;
                }
            }
            0x8025F458 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025F460u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026005C; return;
            }
            0x8025F460 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260048; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F468; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f468(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F468 => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[14] as u32).wrapping_add(0x3E)) as u64;
                n.r[13] = n.r[9] | 0x4u64;
                n.w8((n.r[14] as u32).wrapping_add(0x3E), n.r[13] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F494u64;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7290; return;
            }
            0x8025F494 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[25] as u32).wrapping_add(0x3F), n.r[11] as u8);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x7310)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x7310), n.r[8] as u16);
                n.r[9] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[14] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(16, (n.r[14] as u32).wrapping_add(0x28));
                n.fpu_mtc1(4, n.r[13] as u32);
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.fpu_w(32, 6, 4);
                n.r[1] = 0x3F01u64;
                n.fpu_s(3, 10, 6, 8);
                n.fpu_s(3, 18, 10, 16);
                n.fpu_s(13, 4, 18, 0);
                n.r[10] = n.fpu_mfc1(4);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[10] as u32);
                n.r[12] = n.r8((n.r[25] as u32).wrapping_add(0x2)) as u64;
                n.r[10] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[8] = n.r[12] & 0x3Fu64;
                n.r[12] = n.r16((n.r[14] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[25] = n.r8((n.r[10] as u32).wrapping_add(0xC)) as u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025F514; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f514(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F514 => {
                cyc += 23;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.multu(n.r[25] as u32, n.r[12] as u32);
                n.r[11] = n.r8((n.r[15] as u32).wrapping_add(0xD)) as u64;
                n.r[24] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[8] = n.lo;
                n.multu(n.r[8] as u32, n.r[11] as u32);
                n.r[9] = n.lo;
                n.div(n.r[9] as i32, n.r[1] as i32);
                n.r[13] = n.lo;
                n.r[1] = 0x7FFFu64;
                n.multu(n.r[24] as u32, n.r[13] as u32);
                n.r[10] = n.lo;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[14] = n.lo;
                let b_taken = (n.r[14] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F578; return;
                } else {
                    cur_pc = 0x8025F570;
                }
            }
            0x8025F570 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F604; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F578; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f578(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F578 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[8] = n.r[15] & 0x3Fu64;
                n.r[15] = n.r16((n.r[12] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[14] = n.r8((n.r[10] as u32).wrapping_add(0xC)) as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.multu(n.r[14] as u32, n.r[15] as u32);
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[13] as u32).wrapping_add(0xD)) as u64;
                n.r[1] = 0x3F01u64;
                n.r[24] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[8] = n.lo;
                n.multu(n.r[8] as u32, n.r[25] as u32);
                n.r[11] = n.lo;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[9] = n.lo;
                n.r[1] = 0x7FFFu64;
                n.multu(n.r[24] as u32, n.r[9] as u32);
                n.r[10] = n.lo;
                n.div(n.r[10] as i32, n.r[1] as i32);
                cur_pc = 0x8025F5F8;
            }
            0x8025F5F8 => {
                cyc += 4;
                n.r[12] = n.lo;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8025F604; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f604(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F604 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = 0u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F620u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x8025F620 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F63Cu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x8025F63C => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[8] as u32).wrapping_add(0x3C)) as u64;
                n.r[24] = n.r8((n.r[11] as u32).wrapping_add(0xC)) as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x8025F664;
                } else {
                    cur_pc = 0x8025F65C;
                }
            }
            0x8025F65C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[10];
                if b_taken {
                    cur_pc = 0x8025F668;
                } else {
                    cur_pc = 0x8025F664;
                }
            }
            0x8025F664 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8025F668;
            }
            0x8025F668 => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (127i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F694; return;
                } else {
                    cur_pc = 0x8025F674;
                }
            }
            0x8025F674 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8025F688;
                } else {
                    cur_pc = 0x8025F680;
                }
            }
            0x8025F680 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[12];
                if b_taken {
                    cur_pc = 0x8025F68C;
                } else {
                    cur_pc = 0x8025F688;
                }
            }
            0x8025F688 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x8025F68C;
            }
            0x8025F68C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x9B), n.r[17] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F69C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F694; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f694(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F694 => {
                cyc += 3;
                n.r[14] = 0x7Fu64;
                n.w8((n.r[29] as u32).wrapping_add(0x9B), n.r[14] as u8);
                cur_pc = 0x8025F69C;
            }
            0x8025F69C => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F6B4u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7320; return;
            }
            0x8025F6B4 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[8] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(8, (n.r[8] as u32).wrapping_add(0x28));
                n.r[5] = ((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 6, 8);
                n.r[6] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF8025F6DCu64;
                n.cycles = cyc; n.pc = 0x802D73B0; return;
            }
            0x8025F6DC => {
                cyc += 9;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[24] as u32).wrapping_add(0x3)) as u64;
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x3D)) as u64;
                n.r[10] = n.r[9] & 0xFu64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x8025F708;
                } else {
                    cur_pc = 0x8025F700;
                }
            }
            0x8025F700 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0u64;
                if b_taken {
                    cur_pc = 0x8025F70C;
                } else {
                    cur_pc = 0x8025F708;
                }
            }
            0x8025F708 => {
                cyc += 2;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                cur_pc = 0x8025F70C;
            }
            0x8025F70C => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8025F724;
                } else {
                    cur_pc = 0x8025F718;
                }
            }
            0x8025F718 => {
                cyc += 3;
                n.r[15] = 0x7Fu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F740; return;
                } else {
                    cur_pc = 0x8025F724;
                }
            }
            0x8025F724 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F738; return;
                } else {
                    cur_pc = 0x8025F730;
                }
            }
            0x8025F730 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F73C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F738; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f738(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F738 => {
                cyc += 2;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                cur_pc = 0x8025F73C;
            }
            0x8025F73C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[17] as u32);
                cur_pc = 0x8025F740;
            }
            0x8025F740 => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F758u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7440; return;
            }
            0x8025F758 => {
                cyc += 22;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = 0x40u64;
                n.w16((n.r[29] as u32).wrapping_add(0x88), n.r[11] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[24] as u32);
                n.r[25] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[24] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(8, (n.r[24] as u32).wrapping_add(0x28));
                n.r[10] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[10] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 16);
                n.fpu_s(3, 6, 18, 4);
                n.fpu_s(3, 10, 6, 8);
                n.fpu_s(13, 16, 10, 0);
                n.r[14] = n.fpu_mfc1(16);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF8025F7B0u64;
                n.r[6] = n.r[14];
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x8025F7B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025F7B8;
                }
            }
            0x8025F7B8 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[1] = 0x1000u64;
                n.r[13] = n.r16(n.r[15] as u32) as u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F7E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F7CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f7cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F7CC => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x3E)) as u64;
                n.r[9] = n.r[11] & 0x2u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025F7E0;
                }
            }
            0x8025F7E0 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[16] = n.r8((n.r[25] as u32).wrapping_add(0x3F)) as u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x8025F80C;
                } else {
                    cur_pc = 0x8025F7F4;
                }
            }
            0x8025F7F4 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F8C4; return;
                } else {
                    cur_pc = 0x8025F7FC;
                }
            }
            0x8025F7FC => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F8C4; return;
                } else {
                    cur_pc = 0x8025F804;
                }
            }
            0x8025F804 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F8CC; return;
                } else {
                    cur_pc = 0x8025F80C;
                }
            }
            0x8025F80C => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = 0x40u64;
                n.r[31] = 0xFFFFFFFF8025F820u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260148; return;
            }
            0x8025F820 => {
                cyc += 21;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[24] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[14] as u32).wrapping_add(0x28));
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x2C));
                n.r[12] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[5] = ((n.r[14] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[12] as u32);
                n.fpu_w(32, 4, 18);
                n.fpu_s(3, 8, 4, 6);
                n.fpu_s(3, 16, 8, 10);
                n.fpu_s(13, 18, 16, 0);
                n.r[13] = n.fpu_mfc1(18);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[13] as u32);
                n.r[4] = n.r32((n.r[8] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F874u64;
                n.r[7] = n.r[13];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x8025F874 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F8B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F880; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f880(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F880 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[9] = 0x80u64;
                n.w16((n.r[29] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[6] = n.r[11];
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF8025F8A4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x8025F8A4 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[24] as u32).wrapping_add(0x3F), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x8025F8CC;
                } else {
                    cur_pc = 0x8025F8B4;
                }
            }
            0x8025F8B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025F8BCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026005C; return;
            }
            0x8025F8BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8025F8CC;
                } else {
                    cur_pc = 0x8025F8C4;
                }
            }
            0x8025F8C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025F8CCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026005C; return;
            }
            0x8025F8CC => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[1] = 0x2u64;
                n.r[15] = n.r16(n.r[12] as u32) as u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025F8E0;
                }
            }
            0x8025F8E0 => {
                cyc += 3;
                n.r[8] = 0x1000u64;
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[12] as u32, n.r[8] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025F8EC;
                }
            }
            0x8025F8EC => {
                cyc += 9;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[13] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x3C), n.r[13] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[25] as u32).wrapping_add(0x3F)) as u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025F910;
                }
            }
            0x8025F910 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[25] as u32).wrapping_add(0x3C)) as u64;
                n.r[15] = n.r8((n.r[24] as u32).wrapping_add(0xC)) as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F934; return;
                } else {
                    cur_pc = 0x8025F92C;
                }
            }
            0x8025F92C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025F938; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F934; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f934(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F934 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x8025F938;
            }
            0x8025F938 => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (127i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8025F964;
                } else {
                    cur_pc = 0x8025F944;
                }
            }
            0x8025F944 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8025F958;
                } else {
                    cur_pc = 0x8025F950;
                }
            }
            0x8025F950 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[14];
                if b_taken {
                    cur_pc = 0x8025F95C;
                } else {
                    cur_pc = 0x8025F958;
                }
            }
            0x8025F958 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x8025F95C;
            }
            0x8025F95C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x9B), n.r[17] as u8);
                if b_taken {
                    cur_pc = 0x8025F96C;
                } else {
                    cur_pc = 0x8025F964;
                }
            }
            0x8025F964 => {
                cyc += 3;
                n.r[13] = 0x7Fu64;
                n.w8((n.r[29] as u32).wrapping_add(0x9B), n.r[13] as u8);
                cur_pc = 0x8025F96C;
            }
            0x8025F96C => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = n.r8((n.r[29] as u32).wrapping_add(0x9B)) as u64;
                n.r[4] = n.r32((n.r[9] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025F984u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7320; return;
            }
            0x8025F984 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025F98C;
                }
            }
            0x8025F98C => {
                cyc += 9;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.fpu_lwc1(4, (n.r[11] as u32).wrapping_add(0x8));
                n.fpu_swc1(4, (n.r[25] as u32).wrapping_add(0x2C));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[24] as u32).wrapping_add(0x3F)) as u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025F9B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025f9b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025F9B0 => {
                cyc += 9;
                n.fpu_lwc1(6, (n.r[24] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(8, (n.r[24] as u32).wrapping_add(0x28));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[24] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 6, 8);
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[6] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF8025F9D4u64;
                n.cycles = cyc; n.pc = 0x802D73B0; return;
            }
            0x8025F9D4 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[8] as u32).wrapping_add(0x3E)) as u64;
                n.r[14] = n.r[12] & 0x20u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025F9E8;
                }
            }
            0x8025F9E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025F9F0u64;
                n.r[4] = n.r[8];
                n.cycles = cyc; n.pc = 0x802600D8; return;
            }
            0x8025F9F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025F9F8;
                }
            }
            0x8025F9F8 => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[9] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x3D), n.r[9] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[25] as u32).wrapping_add(0x3F)) as u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025FA1C;
                }
            }
            0x8025FA1C => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[25] as u32).wrapping_add(0x3D)) as u64;
                n.r[12] = n.r8((n.r[24] as u32).wrapping_add(0x3)) as u64;
                n.r[14] = n.r[12] & 0xFu64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                let b_taken = (n.r[13] as i64) >= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x8025FA44;
                } else {
                    cur_pc = 0x8025FA3C;
                }
            }
            0x8025FA3C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0u64;
                if b_taken {
                    cur_pc = 0x8025FA48;
                } else {
                    cur_pc = 0x8025FA44;
                }
            }
            0x8025FA44 => {
                cyc += 2;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                cur_pc = 0x8025FA48;
            }
            0x8025FA48 => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (128i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FA60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025FA54; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025fa54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FA54 => {
                cyc += 3;
                n.r[9] = 0x7Fu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x8025FA7C;
                } else {
                    cur_pc = 0x8025FA60;
                }
            }
            0x8025FA60 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x8025FA74;
                } else {
                    cur_pc = 0x8025FA6C;
                }
            }
            0x8025FA6C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = 0u64;
                if b_taken {
                    cur_pc = 0x8025FA78;
                } else {
                    cur_pc = 0x8025FA74;
                }
            }
            0x8025FA74 => {
                cyc += 2;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                cur_pc = 0x8025FA78;
            }
            0x8025FA78 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[17] as u32);
                cur_pc = 0x8025FA7C;
            }
            0x8025FA7C => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025FA94u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D7440; return;
            }
            0x8025FA94 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025FA9C;
                }
            }
            0x8025FA9C => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[24] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x34), n.r[24] as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[15] as u32).wrapping_add(0x3F)) as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025FAC0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025fac0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FAC0 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.r[11] = n.r[9] & 0x3Fu64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[13] = n.r8((n.r[14] as u32).wrapping_add(0xD)) as u64;
                n.r[10] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.multu(n.r[13] as u32, n.r[9] as u32);
                n.r[8] = n.r8((n.r[12] as u32).wrapping_add(0xD)) as u64;
                n.r[1] = 0x3F01u64;
                n.r[24] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[11] = n.lo;
                n.multu(n.r[11] as u32, n.r[8] as u32);
                n.r[10] = n.lo;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.r[1] = 0x7FFFu64;
                n.multu(n.r[24] as u32, n.r[25] as u32);
                n.r[14] = n.lo;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[15] = n.lo;
                cur_pc = 0x8025FB40;
            }
            0x8025FB40 => {
                cyc += 2;
                let b_taken = (n.r[15] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FB50; return;
                } else {
                    cur_pc = 0x8025FB48;
                }
            }
            0x8025FB48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FBDC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025FB50; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025fb50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FB50 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[11] = n.r[12] & 0x3Fu64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0xD)) as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[12] as u32);
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[25] as u32).wrapping_add(0xD)) as u64;
                n.r[1] = 0x3F01u64;
                n.r[24] = n.r16(n.r[10] as u32) as i16 as i64 as u64;
                n.r[11] = n.lo;
                n.multu(n.r[11] as u32, n.r[13] as u32);
                n.r[8] = n.lo;
                n.div(n.r[8] as i32, n.r[1] as i32);
                n.r[10] = n.lo;
                n.r[1] = 0x7FFFu64;
                n.multu(n.r[24] as u32, n.r[10] as u32);
                n.r[14] = n.lo;
                n.div(n.r[14] as i32, n.r[1] as i32);
                cur_pc = 0x8025FBD0;
            }
            0x8025FBD0 => {
                cyc += 4;
                n.r[9] = n.lo;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8025FBDC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025fbdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FBDC => {
                cyc += 7;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[7] = 0x3E8u64;
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025FBF8u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x8025FBF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025FC00;
                }
            }
            0x8025FC00 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[11] = n.r8((n.r[25] as u32).wrapping_add(0x3F)) as u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025FC14; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025fc14(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FC14 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[25] as u32).wrapping_add(0x28));
                n.fpu_lwc1(8, (n.r[25] as u32).wrapping_add(0x2C));
                n.r[8] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.r[1] = 0x3F01u64;
                n.fpu_mtc1(16, n.r[24] as u32);
                n.fpu_w(32, 18, 16);
                n.fpu_s(3, 6, 18, 4);
                n.fpu_s(3, 10, 6, 8);
                n.fpu_s(13, 16, 10, 0);
                n.r[14] = n.fpu_mfc1(16);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[14] as u32);
                n.r[12] = n.r8((n.r[15] as u32).wrapping_add(0x2)) as u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[11] = n.r[12] & 0x3Fu64;
                n.r[12] = n.r16((n.r[25] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0xD)) as u64;
                n.r[8] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[12] as u32);
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0xD)) as u64;
                n.r[10] = n.r16(n.r[24] as u32) as i16 as i64 as u64;
                n.r[11] = n.lo;
                n.multu(n.r[11] as u32, n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8025FC94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025fc94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FC94 => {
                cyc += 15;
                n.r[8] = n.lo;
                n.div(n.r[8] as i32, n.r[1] as i32);
                n.r[24] = n.lo;
                n.r[1] = 0x7FFFu64;
                n.multu(n.r[10] as u32, n.r[24] as u32);
                n.r[14] = n.lo;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FCD8; return;
                } else {
                    cur_pc = 0x8025FCD0;
                }
            }
            0x8025FCD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FD64; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025FCD8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025fcd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FCD8 => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[11] = n.r[13] & 0x3Fu64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[25] = n.r8((n.r[14] as u32).wrapping_add(0xD)) as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.multu(n.r[25] as u32, n.r[13] as u32);
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[24] as u32).wrapping_add(0xD)) as u64;
                n.r[1] = 0x3F01u64;
                n.r[10] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[11] = n.lo;
                n.multu(n.r[11] as u32, n.r[15] as u32);
                n.r[9] = n.lo;
                n.div(n.r[9] as i32, n.r[1] as i32);
                n.r[8] = n.lo;
                n.r[1] = 0x7FFFu64;
                n.multu(n.r[10] as u32, n.r[8] as u32);
                n.r[14] = n.lo;
                n.div(n.r[14] as i32, n.r[1] as i32);
                cur_pc = 0x8025FD58;
            }
            0x8025FD58 => {
                cyc += 4;
                n.r[12] = n.lo;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x8025FD64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025fd64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FD64 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025FD80u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x8025FD80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025FD88;
                }
            }
            0x8025FD88 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[24] as u32).wrapping_add(0x3E)) as u64;
                n.r[15] = n.r[11] & 0x2u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025FD9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025fd9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FD9C => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.r[15] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.r[14] = n.r[8] & 0x3Fu64;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[10] = n.r8((n.r[15] as u32).wrapping_add(0xD)) as u64;
                n.r[12] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.multu(n.r[10] as u32, n.r[8] as u32);
                n.r[9] = n.r8((n.r[11] as u32).wrapping_add(0xD)) as u64;
                n.r[1] = 0x3F01u64;
                n.r[13] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.r[14] = n.lo;
                n.multu(n.r[14] as u32, n.r[9] as u32);
                n.r[12] = n.lo;
                n.div(n.r[12] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.r[1] = 0x7FFFu64;
                n.multu(n.r[13] as u32, n.r[25] as u32);
                n.r[15] = n.lo;
                n.div(n.r[15] as i32, n.r[1] as i32);
                n.r[24] = n.lo;
                cur_pc = 0x8025FE1C;
            }
            0x8025FE1C => {
                cyc += 2;
                let b_taken = (n.r[24] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FE2C; return;
                } else {
                    cur_pc = 0x8025FE24;
                }
            }
            0x8025FE24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FEB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025FE2C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025fe2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FE2C => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x2)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[14] = n.r[11] & 0x3Fu64;
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0xD)) as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x6C28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.multu(n.r[24] as u32, n.r[11] as u32);
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[25] as u32).wrapping_add(0xD)) as u64;
                n.r[1] = 0x3F01u64;
                n.r[13] = n.r16(n.r[12] as u32) as i16 as i64 as u64;
                n.r[14] = n.lo;
                n.multu(n.r[14] as u32, n.r[10] as u32);
                n.r[9] = n.lo;
                n.div(n.r[9] as i32, n.r[1] as i32);
                n.r[12] = n.lo;
                n.r[1] = 0x7FFFu64;
                n.multu(n.r[13] as u32, n.r[12] as u32);
                n.r[15] = n.lo;
                n.div(n.r[15] as i32, n.r[1] as i32);
                cur_pc = 0x8025FEAC;
            }
            0x8025FEAC => {
                cyc += 4;
                n.r[8] = n.lo;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8025FEB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025feb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FEB8 => {
                cyc += 21;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[10] as u32).wrapping_add(0x28));
                n.fpu_lwc1(10, (n.r[10] as u32).wrapping_add(0x2C));
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[14] as u32);
                n.fpu_w(32, 4, 18);
                n.fpu_s(3, 8, 4, 6);
                n.fpu_s(3, 16, 8, 10);
                n.fpu_s(13, 18, 16, 0);
                n.r[13] = n.fpu_mfc1(18);
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[13] as u32);
                n.r[4] = n.r32((n.r[12] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025FF0Cu64;
                n.r[7] = n.r[13];
                n.cycles = cyc; n.pc = 0x802D71F0; return;
            }
            0x8025FF0C => {
                cyc += 9;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[15] = 0x2u64;
                n.w16((n.r[29] as u32).wrapping_add(0x88), n.r[15] as u16);
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF8025FF30u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6C8C; return;
            }
            0x8025FF30 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[24] as u32).wrapping_add(0x3E)) as u64;
                n.r[25] = n.r[11] & 0x20u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025FF44;
                }
            }
            0x8025FF44 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025FF4Cu64;
                n.r[4] = n.r[24];
                n.cycles = cyc; n.pc = 0x802600D8; return;
            }
            0x8025FF4C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    cur_pc = 0x8025FF54;
                }
            }
            0x8025FF54 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8025FF5Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026005C; return;
            }
            0x8025FF5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8025FFF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8025FF64; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8025ff64(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8025FF64 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[14] as u32).wrapping_add(0x3E)) as u64;
                n.r[12] = n.r[9] & 0x10u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8025FFF4;
                } else {
                    cur_pc = 0x8025FF78;
                }
            }
            0x8025FF78 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[14] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8025FF8Cu64;
                n.r[5] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8025FF8C => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = 0x8u64;
                n.r[31] = 0xFFFFFFFF8025FFA4u64;
                n.r[6] = n.r16((n.r[13] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            0x8025FFA4 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = 0x4u64;
                n.r[31] = 0xFFFFFFFF8025FFB8u64;
                n.r[6] = n.r8((n.r[15] as u32).wrapping_add(0x3C)) as u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            0x8025FFB8 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = 0x100u64;
                n.r[31] = 0xFFFFFFFF8025FFCCu64;
                n.r[6] = n.r8((n.r[8] as u32).wrapping_add(0x3D)) as u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            0x8025FFCC => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = 0x10u64;
                n.r[31] = 0xFFFFFFFF8025FFE0u64;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260AB8; return;
            }
            0x8025FFE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8025FFF4;
                } else {
                    cur_pc = 0x8025FFE8;
                }
            }
            0x8025FFE8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8025FFF4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF910C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8025FFF4 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[24] = n.r16(n.r[25] as u32) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[12] as u32);
                n.r[9] = n.r[24] & 0x2D1u64;
                let b_taken = n.r[12] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80260024; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80260010; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

