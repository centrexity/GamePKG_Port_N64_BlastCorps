// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802B3034 {
            if v_pc < 0x802B27F4 {
                if v_pc < 0x802B2378 {
                    if v_pc < 0x802B2180 {
                        if v_pc >= 0x802B2008 && v_pc <= 0x802B2070 { f_802b2008(n); }
                        else                         if v_pc >= 0x802B2080 && v_pc <= 0x802B20F0 { f_802b2080(n); }
                        else                         if v_pc >= 0x802B20F4 && v_pc <= 0x802B2164 { f_802b20f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B2180 && v_pc <= 0x802B2214 { f_802b2180(n); }
                        else                         if v_pc >= 0x802B2220 && v_pc <= 0x802B22BC { f_802b2220(n); }
                        else                         if v_pc >= 0x802B22CC && v_pc <= 0x802B2370 { f_802b22cc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B2564 {
                        if v_pc >= 0x802B2378 && v_pc <= 0x802B2414 { f_802b2378(n); }
                        else                         if v_pc >= 0x802B2420 && v_pc <= 0x802B24A8 { f_802b2420(n); }
                        else                         if v_pc >= 0x802B24BC && v_pc <= 0x802B2550 { f_802b24bc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B2564 && v_pc <= 0x802B25EC { f_802b2564(n); }
                        else                         if v_pc >= 0x802B2600 && v_pc <= 0x802B26A8 { f_802b2600(n); }
                        else                         if v_pc >= 0x802B26B4 && v_pc <= 0x802B2754 { f_802b26b4(n); }
                        else                         if v_pc >= 0x802B2768 && v_pc <= 0x802B27F0 { f_802b2768(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802B2C18 {
                    if v_pc < 0x802B29C0 {
                        if v_pc >= 0x802B27F4 && v_pc <= 0x802B2840 { f_802b27f4(n); }
                        else                         if v_pc >= 0x802B2888 && v_pc <= 0x802B28F0 { f_802b2888(n); }
                        else                         if v_pc >= 0x802B2900 && v_pc <= 0x802B29A4 { f_802b2900(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B29C0 && v_pc <= 0x802B2A40 { f_802b29c0(n); }
                        else                         if v_pc >= 0x802B2A4C && v_pc <= 0x802B2A4C { f_802b2a4c(n); }
                        else                         if v_pc >= 0x802B2ACC && v_pc <= 0x802B2B64 { f_802b2acc(n); }
                        else                         if v_pc >= 0x802B2B78 && v_pc <= 0x802B2C04 { f_802b2b78(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B2DB8 {
                        if v_pc >= 0x802B2C18 && v_pc <= 0x802B2C18 { f_802b2c18(n); }
                        else                         if v_pc >= 0x802B2C94 && v_pc <= 0x802B2D04 { f_802b2c94(n); }
                        else                         if v_pc >= 0x802B2D14 && v_pc <= 0x802B2DA4 { f_802b2d14(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B2DB8 && v_pc <= 0x802B2E58 { f_802b2db8(n); }
                        else                         if v_pc >= 0x802B2E6C && v_pc <= 0x802B2EF8 { f_802b2e6c(n); }
                        else                         if v_pc >= 0x802B2F1C && v_pc <= 0x802B2F8C { f_802b2f1c(n); }
                        else                         if v_pc >= 0x802B2FA0 && v_pc <= 0x802B302C { f_802b2fa0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802B38BC {
                if v_pc < 0x802B348C {
                    if v_pc < 0x802B3234 {
                        if v_pc >= 0x802B3034 && v_pc <= 0x802B30B0 { f_802b3034(n); }
                        else                         if v_pc >= 0x802B30E4 && v_pc <= 0x802B3180 { f_802b30e4(n); }
                        else                         if v_pc >= 0x802B3188 && v_pc <= 0x802B322C { f_802b3188(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B3234 && v_pc <= 0x802B32AC { f_802b3234(n); }
                        else                         if v_pc >= 0x802B32D0 && v_pc <= 0x802B3364 { f_802b32d0(n); }
                        else                         if v_pc >= 0x802B336C && v_pc <= 0x802B33DC { f_802b336c(n); }
                        else                         if v_pc >= 0x802B33F4 && v_pc <= 0x802B3484 { f_802b33f4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B363C {
                        if v_pc >= 0x802B348C && v_pc <= 0x802B3530 { f_802b348c(n); }
                        else                         if v_pc >= 0x802B3538 && v_pc <= 0x802B3590 { f_802b3538(n); }
                        else                         if v_pc >= 0x802B3594 && v_pc <= 0x802B3630 { f_802b3594(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B363C && v_pc <= 0x802B36B4 { f_802b363c(n); }
                        else                         if v_pc >= 0x802B36BC && v_pc <= 0x802B373C { f_802b36bc(n); }
                        else                         if v_pc >= 0x802B375C && v_pc <= 0x802B3800 { f_802b375c(n); }
                        else                         if v_pc >= 0x802B3810 && v_pc <= 0x802B38B4 { f_802b3810(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802B3D00 {
                    if v_pc < 0x802B3A90 {
                        if v_pc >= 0x802B38BC && v_pc <= 0x802B3944 { f_802b38bc(n); }
                        else                         if v_pc >= 0x802B3968 && v_pc <= 0x802B39E4 { f_802b3968(n); }
                        else                         if v_pc >= 0x802B39F4 && v_pc <= 0x802B3A78 { f_802b39f4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B3A90 && v_pc <= 0x802B3B10 { f_802b3a90(n); }
                        else                         if v_pc >= 0x802B3B34 && v_pc <= 0x802B3BC8 { f_802b3b34(n); }
                        else                         if v_pc >= 0x802B3BD0 && v_pc <= 0x802B3C4C { f_802b3bd0(n); }
                        else                         if v_pc >= 0x802B3C54 && v_pc <= 0x802B3CF8 { f_802b3c54(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802B3E40 {
                        if v_pc >= 0x802B3D00 && v_pc <= 0x802B3D60 { f_802b3d00(n); }
                        else                         if v_pc >= 0x802B3D64 && v_pc <= 0x802B3DB8 { f_802b3d64(n); }
                        else                         if v_pc >= 0x802B3DBC && v_pc <= 0x802B3E38 { f_802b3dbc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802B3E40 && v_pc <= 0x802B3ED0 { f_802b3e40(n); }
                        else                         if v_pc >= 0x802B3EE4 && v_pc <= 0x802B3F78 { f_802b3ee4(n); }
                        else                         if v_pc >= 0x802B3F7C && v_pc <= 0x802B3FC4 { f_802b3f7c(n); }
                        else                         if v_pc >= 0x802B3FF0 && v_pc <= 0x802B3FF0 { f_802b3ff0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802B2008 || nxt > 0x802B3FF0 { return; }
    }
}

pub fn f_802b2008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2008 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B2024;
                } else {
                    cur_pc = 0x802B2010;
                }
            }
            0x802B2010 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B2024u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B2024 => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B2030;
                } else {
                    cur_pc = 0x802B202C;
                }
            }
            0x802B202C => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B2030;
            }
            0x802B2030 => {
                cyc += 2;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    cur_pc = 0x802B2054;
                } else {
                    cur_pc = 0x802B2038;
                }
            }
            0x802B2038 => {
                cyc += 6;
                n.r[3] = 0x18u64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802B2054;
                } else {
                    cur_pc = 0x802B2050;
                }
            }
            0x802B2050 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802B2050); return;
            }
            0x802B2054 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B2068u64;
                n.r[3] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B2068 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B2070;
                }
            }
            0x802B2070 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2080u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2080(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2080 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2110; return;
                } else {
                    cur_pc = 0x802B2088;
                }
            }
            0x802B2088 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B20B0;
                } else {
                    cur_pc = 0x802B2094;
                }
            }
            0x802B2094 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B20A8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B20A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B20C4;
                } else {
                    cur_pc = 0x802B20B0;
                }
            }
            0x802B20B0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B20C4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B20C4 => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B20D0;
                } else {
                    cur_pc = 0x802B20CC;
                }
            }
            0x802B20CC => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B20D0;
            }
            0x802B20D0 => {
                cyc += 2;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B20F4; return;
                } else {
                    cur_pc = 0x802B20D8;
                }
            }
            0x802B20D8 => {
                cyc += 6;
                n.r[3] = 0x18u64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B20F4; return;
                } else {
                    cur_pc = 0x802B20F0;
                }
            }
            0x802B20F0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802B20F0); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b20f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B20F4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B2108u64;
                n.r[3] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B2108 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B2110;
                }
            }
            0x802B2110 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B2120;
                } else {
                    cur_pc = 0x802B211C;
                }
            }
            0x802B211C => {
                cyc += 2;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B2120;
            }
            0x802B2120 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (120i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B218C; return;
                } else {
                    cur_pc = 0x802B212C;
                }
            }
            0x802B212C => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802B2150;
                } else {
                    cur_pc = 0x802B2134;
                }
            }
            0x802B2134 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B2148u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B2148 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B2164;
                } else {
                    cur_pc = 0x802B2150;
                }
            }
            0x802B2150 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802B2164u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B2164 => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B2180u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2180(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2180 => {
                cyc += 3;
                n.r[2] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA2), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2070; return;
                } else {
                    cur_pc = 0x802B218C;
                }
            }
            0x802B218C => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802B21B0;
                } else {
                    cur_pc = 0x802B2194;
                }
            }
            0x802B2194 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B21A8u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B21A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B21C4;
                } else {
                    cur_pc = 0x802B21B0;
                }
            }
            0x802B21B0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B21C4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B21C4 => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B21E0u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B21E0 => {
                cyc += 3;
                n.r[2] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA2), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B1FD0; return;
                } else {
                    cur_pc = 0x802B21EC;
                }
            }
            0x802B21EC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7844)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802B2214;
                } else {
                    cur_pc = 0x802B21FC;
                }
            }
            0x802B21FC => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x51u64;
                n.r[31] = 0xFFFFFFFF802B2214u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7844)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802B2214 => {
                cyc += 3;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x9C)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B22BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B2220; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2220(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2220 => {
                cyc += 3;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x9D)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2364; return;
                } else {
                    cur_pc = 0x802B222C;
                }
            }
            0x802B222C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_sub(0x2026)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2364; return;
                } else {
                    cur_pc = 0x802B223C;
                }
            }
            0x802B223C => {
                cyc += 6;
                n.r[21] = 0x1BEu64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[21] as u16);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2254u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B2254 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B2260;
                }
            }
            0x802B2260 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B2274u64;
                n.r[3] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B2274 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B2288u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B2288 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B229Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B229C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B22B0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B22B0 => {
                cyc += 3;
                n.r[21] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B22BC;
                }
            }
            0x802B22BC => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[3] = ((n.r[3] as i32) >> 1) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B22CCu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                n.cycles = cyc; n.pc = 0x802794A4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b22cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B22CC => {
                cyc += 9;
                n.fpu_mtc1(2, 0u32);
                n.r[21] = 0x3u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[3] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B22F0u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B22F0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B2304u64;
                n.r[3] = 0x3u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B2304 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B2318u64;
                n.r[3] = 0x21u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B2318 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B232Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B232C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B2340u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B2340 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B2354u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B2354 => {
                cyc += 4;
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B2364;
                }
            }
            0x802B2364 => {
                cyc += 3;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[3] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2378; return;
                } else {
                    cur_pc = 0x802B2370;
                }
            }
            0x802B2370 => {
                cyc += 3;
                n.r[3] = 0x3Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                n.cycles = cyc; n.pc = 0x802B2378; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2378(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2378 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B2380u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802B2380 => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B239Cu64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B239C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B23B0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802B23B0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B23C4u64;
                n.r[3] = 0x32u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B23C4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B23D8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B23D8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B23ECu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B23EC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B2400u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B2400 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B2408u64;
                n.cycles = cyc; n.pc = 0x802794A4; return;
            }
            0x802B2408 => {
                cyc += 3;
                n.r[21] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B2414;
                }
            }
            0x802B2414 => {
                cyc += 3;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x9C)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2520; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B2420; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2420(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2420 => {
                cyc += 3;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x9D)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802B2460;
                } else {
                    cur_pc = 0x802B242C;
                }
            }
            0x802B242C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_sub(0x2026)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802B2460;
                } else {
                    cur_pc = 0x802B243C;
                }
            }
            0x802B243C => {
                cyc += 6;
                n.r[21] = 0x1BEu64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[21] as u16);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2454u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B2454 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B2460;
                }
            }
            0x802B2460 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B2468u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802B2468 => {
                cyc += 3;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[3] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802B247C;
                } else {
                    cur_pc = 0x802B2474;
                }
            }
            0x802B2474 => {
                cyc += 3;
                n.r[3] = 0x3Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                cur_pc = 0x802B247C;
            }
            0x802B247C => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B2498u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B2498 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B24A8u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802B24A8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B24BCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b24bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B24BC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B24D0u64;
                n.r[3] = 0x32u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B24D0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B24E4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B24E4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B24F8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B24F8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B250Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B250C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B2514u64;
                n.cycles = cyc; n.pc = 0x802794A4; return;
            }
            0x802B2514 => {
                cyc += 3;
                n.r[21] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B2520;
                }
            }
            0x802B2520 => {
                cyc += 12;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.fpu_mtc1(2, 0u32);
                n.r[21] = 0x3u64;
                n.r[3] = ((n.r[3] as i32) >> 1) as i64 as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[3] = 0x3u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B2550u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B2550 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B2564u64;
                n.r[3] = 0x3u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2564(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2564 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2574u64;
                n.r[2] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802B2574 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B2588u64;
                n.r[3] = 0x21u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B2588 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B259Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B259C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B25B0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B25B0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B25C4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B25C4 => {
                cyc += 4;
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B25D4;
                }
            }
            0x802B25D4 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7844)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2600; return;
                } else {
                    cur_pc = 0x802B25E4;
                }
            }
            0x802B25E4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B25ECu64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802B25EC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x4Bu64;
                n.r[31] = 0xFFFFFFFF802B2600u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2600(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2600 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x22E0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2984)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x2u64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B262Cu64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B262C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B2634u64;
                n.cycles = cyc; n.pc = 0x802BCC10; return;
            }
            0x802B2634 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2644u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B2644 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    cur_pc = 0x802B2650;
                }
            }
            0x802B2650 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B2658u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802794A4; return;
            }
            0x802B2658 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B266Cu64;
                n.r[3] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B266C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B2680u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B2680 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B2694u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B2694 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B26A8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B26A8 => {
                cyc += 3;
                n.r[21] = 0x4u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2754; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B26B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b26b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B26B4 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x22E0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2984)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x2u64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B26E0u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B26E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B26E8u64;
                n.cycles = cyc; n.pc = 0x802BCC10; return;
            }
            0x802B26E8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B26F8u64;
                n.r[2] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802B26F8 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B2754;
                } else {
                    cur_pc = 0x802B2704;
                }
            }
            0x802B2704 => {
                cyc += 10;
                n.fpu_mtc1(2, 0u32);
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), n.r[3] as u8);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[3] = 0x0u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B272Cu64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B272C => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDC10)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B2748u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B2748 => {
                cyc += 3;
                n.r[21] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                if b_taken {
                    cur_pc = 0x802B2754;
                } else {
                    cur_pc = 0x802B2754;
                }
            }
            0x802B2754 => {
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

pub fn f_802b2768(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2768 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFC4)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B27AC;
                } else {
                    cur_pc = 0x802B2798;
                }
            }
            0x802B2798 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDFC8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B27BC;
                } else {
                    cur_pc = 0x802B27AC;
                }
            }
            0x802B27AC => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDFCC)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B27BC;
            }
            0x802B27BC => {
                cyc += 13;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFDFBC)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFDFC0)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (4096i64) { 1 } else { 0 };
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                let b_taken = n.r[1] != 0u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B27F4; return;
                } else {
                    cur_pc = 0x802B27F0;
                }
            }
            0x802B27F0 => {
                cyc += 2;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B27F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b27f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B27F4 => {
                cyc += 7;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.w16(n.r[23] as u32, 0u64 as u16);
                n.w16((n.r[23] as u32).wrapping_add(0x4), 0u64 as u16);
                n.r[31] = 0xFFFFFFFF802B2810u64;
                n.r[23] = 0x6590u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802B2810 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802B2834;
                } else {
                    cur_pc = 0x802B2824;
                }
            }
            0x802B2824 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFDFC8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B2840;
                } else {
                    cur_pc = 0x802B2834;
                }
            }
            0x802B2834 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFDFCC)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802B2840;
            }
            0x802B2840 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDFC4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDFBC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFC0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x2u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2888u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2888(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2888 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFDFC4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B28A8u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802B28A8 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B28B8 => {
                cyc += 2;
                n.r[14] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                cur_pc = 0x802B28BC;
            }
            0x802B28BC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[14] == 0u64;
                n.r[19] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802B28F0;
                } else {
                    cur_pc = 0x802B28CC;
                }
            }
            0x802B28CC => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802B28EC;
                } else {
                    cur_pc = 0x802B28DC;
                }
            }
            0x802B28DC => {
                cyc += 2;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B28EC;
                } else {
                    cur_pc = 0x802B28E4;
                }
            }
            0x802B28E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[19] = 0x78u64;
                if b_taken {
                    cur_pc = 0x802B28F0;
                } else {
                    cur_pc = 0x802B28EC;
                }
            }
            0x802B28EC => {
                cyc += 2;
                n.r[19] = 0x32u64;
                cur_pc = 0x802B28F0;
            }
            0x802B28F0 => {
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

pub fn f_802b2900(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2900 => {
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
            0x802B295C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFDF10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2978u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC7DC; return;
            }
            0x802B2978 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B2988 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFDF10)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B29A4u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFDFB8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AC85C; return;
            }
            0x802B29A4 => {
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

pub fn f_802b29c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B29C0 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[13]);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE398)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE39C)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE3A0)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE39C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE3A0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B2A40u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802B2A40 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B2A4Cu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE2E0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2a4c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2A4C => {
                cyc += 33;
                n.r[9] = 0x130u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.r[9] = 0x16Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFED0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0x16Au64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.r[9] = 0x130u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE96u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x140u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.r[9] = 0x172u64;
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFEC0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x172u64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.r[9] = 0x140u64;
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE8Eu64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B2ACC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2acc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2ACC => {
                cyc += 23;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7840), 0u64 as u16);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE3AF)) as i32 as i64 as u64;
                n.r[10] = 0x32u64;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.w8(n.r[9] as u32, n.r[10] as u8);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE3A4)) as i32 as i64 as u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[9] as u32);
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2B28u64;
                n.r[24] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            0x802B2B28 => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFE398)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFE39C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFE3A0)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B2B64u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802B2B64 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B2B78u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2b78(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2B78 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B2B8Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B2B8C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B2BA0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B2BA0 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B2BB8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802B2BB8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B2BCCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B2BCC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802B2BE0u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B2BE0 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2BF0u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802B2BF0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B2C04u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B2C04 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802B2C18u64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2c18(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2C18 => {
                cyc += 31;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x5u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x78u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x78u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x5u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xDCu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0xDCu64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B2C94u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.cycles = cyc; n.pc = 0x802A6F00; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2c94(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2C94 => {
                cyc += 22;
                n.r[9] = 0x64u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C4F), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C4E), 0u64 as u8);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE3AE)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C50), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1C78), 0u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE398)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x3u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2CECu64;
                n.r[11] = 0x2AF8u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802B2CEC => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x3u64;
                n.r[5] = 0x50u64;
                n.r[6] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802B2D04u64;
                n.r[7] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802B2D04 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2D14u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802B327C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2d14(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2D14 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE398)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE3A0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE39C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2D4Cu64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802B2D4C => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A69), n.r[8] as u8);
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
            0x802B2D7C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE2E0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B2DA4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B2DA4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B2DB8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2db8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2DB8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B2DCCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B2DCC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B2DE0u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B2DE0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B2DF4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B2DF4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B2E08u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B2E08 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B2E1Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802B2E1C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802B2E30u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B2E30 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B2E44u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B2E44 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B2E58u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B2E58 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B2E6Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2e6c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2E6C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B2E80u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802B2E80 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2314)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2E90u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802B2E90 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2314)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2EA0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802B2EA0 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2314)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2EB0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802B2EB0 => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2314)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2EC0u64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802B2EC0 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xD48u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x3E8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[31] = 0xFFFFFFFF802B2EE8u64;
                n.r[5] = 0x8Cu64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            0x802B2EE8 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B2EF8 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE2E0)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B2F40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B2F1C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b2f1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2F1C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B2F40;
                } else {
                    cur_pc = 0x802B2F2C;
                }
            }
            0x802B2F2C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B2F40;
                } else {
                    cur_pc = 0x802B2F3C;
                }
            }
            0x802B2F3C => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802B2F40;
            }
            0x802B2F40 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B2F54 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE2E0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x1C64)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x1C60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B2F84u64;
                n.r[6] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802B2F84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B2F8Cu64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802B2F8C => {
                cyc += 5;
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

pub fn f_802b2fa0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B2FA0 => {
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
                cur_pc = 0x802B2FD0;
            }
            0x802B2FD0 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE2E0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                cur_pc = 0x802B3020;
            }
            0x802B3020 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B302Cu64;
                n.r[24] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802B302C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3034u64;
                n.cycles = cyc; n.pc = 0x802B3E40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3034(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3034 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B3060u64;
                n.r[5] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802B3060 => {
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
            0x802B30B0 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[7] = 0x3u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B30E4u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b30e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B30E4 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B30F4 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE2E0)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B3130u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802B3130 => {
                cyc += 8;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6A), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x6C), n.r[12] as u16);
                n.r[2] = 0x0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B3150u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6E), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802B3150 => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B315Cu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802B315C => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.w16((n.r[28] as u32).wrapping_add(0x70), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x72), n.r[12] as u16);
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B3180 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE2E0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B3188; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3188(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3188 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[10]);
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x6E)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.r[17] = n.r16((n.r[28] as u32).wrapping_add(0x70)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B31BCu64;
                n.r[18] = n.r16((n.r[28] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB9A4; return;
            }
            0x802B31BC => {
                cyc += 5;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[8] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[8] as u16);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B31D0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802B31D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B31D8u64;
                n.cycles = cyc; n.pc = 0x802B3FF0; return;
            }
            0x802B31D8 => {
                cyc += 21;
                n.r[8] = n.r[11];
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r[12];
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[25] = 0x2D4u64;
                n.r[30] = 0x260u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B322Cu64;
                n.r[24] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802B322C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3234u64;
                n.cycles = cyc; n.pc = 0x802B3E40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3234(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3234 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B3260u64;
                n.r[5] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802B3260 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B327C => {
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
                cur_pc = 0x802B32AC;
            }
            0x802B32AC => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802B32D0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B30B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b32d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B32D0 => {
                cyc += 11;
                n.r[28] = 0xFFFFFFFF803F0000u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFE2E0)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B32FCu64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802B32FC => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802B3310;
                } else {
                    cur_pc = 0x802B3308;
                }
            }
            0x802B3308 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3310u64;
                n.cycles = cyc; n.pc = 0x802B37B0; return;
            }
            0x802B3310 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x7BFF)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802B3328;
                } else {
                    cur_pc = 0x802B3320;
                }
            }
            0x802B3320 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3328u64;
                n.cycles = cyc; n.pc = 0x802CB690; return;
            }
            0x802B3328 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3330u64;
                n.cycles = cyc; n.pc = 0x802B3FF0; return;
            }
            0x802B3330 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3338u64;
                n.cycles = cyc; n.pc = 0x802B3F78; return;
            }
            0x802B3338 => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0x14u64;
                n.r[31] = 0xFFFFFFFF802B3354u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            0x802B3354 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1C4E)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3374; return;
                } else {
                    cur_pc = 0x802B3364;
                }
            }
            0x802B3364 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B336Cu64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b336c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B336C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B3380;
                } else {
                    cur_pc = 0x802B3374;
                }
            }
            0x802B3374 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C4E), n.r[9] as u8);
                cur_pc = 0x802B3380;
            }
            0x802B3380 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFE3A8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[13] as u32) as u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B33A0u64;
                n.r[23] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802B33A0 => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B33ACu64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802B33AC => {
                cyc += 5;
                n.r[1] = 0x44350000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B33C0u64;
                n.r[15] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802B33C0 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1C50)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802B33DC;
                } else {
                    cur_pc = 0x802B33D0;
                }
            }
            0x802B33D0 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B33DCu64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE3AA)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802B33DC => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[17] = 0xFFFFFFFF803F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B33F4u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b33f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B33F4 => {
                cyc += 14;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[25] = 0x2D4u64;
                n.r[30] = 0x260u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B342Cu64;
                n.r[24] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802B342C => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE39C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE3A0)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B3470;
                } else {
                    cur_pc = 0x802B3454;
                }
            }
            0x802B3454 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802B3468u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B3468 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B3484;
                } else {
                    cur_pc = 0x802B3470;
                }
            }
            0x802B3470 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802B3484u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802B3484 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B348Cu64;
                n.cycles = cyc; n.pc = 0x802B3E40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b348c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B348C => {
                cyc += 19;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x5D00)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[8] = 0x6u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[10] = 0x64u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802B34D8u64;
                n.r[24] = 0x3u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802B34D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B34E0u64;
                n.r[24] = 0x3u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802B34E0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B34E8u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802B34E8 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] != 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x802B3530;
                } else {
                    cur_pc = 0x802B34F8;
                }
            }
            0x802B34F8 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802B3518u64;
                n.r[24] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802B3518 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3590; return;
                } else {
                    cur_pc = 0x802B3528;
                }
            }
            0x802B3528 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B36B4; return;
                } else {
                    cur_pc = 0x802B3530;
                }
            }
            0x802B3530 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3538u64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3538(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3538 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802B3548u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C50), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802B3548 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B355C;
                } else {
                    cur_pc = 0x802B3558;
                }
            }
            0x802B3558 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802B355C;
            }
            0x802B355C => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B356C;
                } else {
                    cur_pc = 0x802B3568;
                }
            }
            0x802B3568 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B356C;
            }
            0x802B356C => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B3580;
                } else {
                    cur_pc = 0x802B3578;
                }
            }
            0x802B3578 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B3580;
            }
            0x802B3580 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3658; return;
                } else {
                    cur_pc = 0x802B3588;
                }
            }
            0x802B3588 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3658; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B3594; return;
                }
            }
            0x802B3590 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.cycles = cyc; n.pc = 0x802B3594; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3594(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3594 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C50), 0u64 as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802B35C8;
                } else {
                    cur_pc = 0x802B35AC;
                }
            }
            0x802B35AC => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE3A0)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFE39C)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B35E0;
                } else {
                    cur_pc = 0x802B35C8;
                }
            }
            0x802B35C8 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[7] = 0xFFFFFFFF803F0000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE39C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFE3A0)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                cur_pc = 0x802B35E0;
            }
            0x802B35E0 => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B3608u64;
                n.r[8] = 0x800u64;
                n.cycles = cyc; n.pc = 0x802A768C; return;
            }
            0x802B3608 => {
                cyc += 6;
                n.r[3] = 0x5u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C4E), n.r[3] as u8);
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) < 0;
                n.r[1] = if (n.r[2] as i64) < (80i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B3630;
                } else {
                    cur_pc = 0x802B3620;
                }
            }
            0x802B3620 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3640; return;
                } else {
                    cur_pc = 0x802B3628;
                }
            }
            0x802B3628 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x50u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3640; return;
                } else {
                    cur_pc = 0x802B3630;
                }
            }
            0x802B3630 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (-79i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3640; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B363C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b363c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B363C => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFB0u64;
                cur_pc = 0x802B3640;
            }
            0x802B3640 => {
                cyc += 4;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as i32) >> 1) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B3650u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[2] as u16);
                n.cycles = cyc; n.pc = 0x802B3E40; return;
            }
            0x802B3650 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B36BC; return;
                } else {
                    cur_pc = 0x802B3658;
                }
            }
            0x802B3658 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3660u64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802B3660 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[31] = 0xFFFFFFFF802B3674u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2740));
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802B3674 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1C56), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802B3688u64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            0x802B3688 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3690u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802B3690 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF803F0000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802B36ACu64;
                n.r[24] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802B36AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B36BC; return;
                } else {
                    cur_pc = 0x802B36B4;
                }
            }
            0x802B36B4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C50), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802B36BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b36bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B36BC => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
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
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                cur_pc = 0x802B3734;
            }
            0x802B3734 => {
                cyc += 3;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x802B373C;
            }
            0x802B373C => {
                cyc += 8;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B375Cu64;
                n.r[5] = 0x3u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b375c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B375C => {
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
            0x802B37B0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFE3AE)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802B37DC;
                } else {
                    cur_pc = 0x802B37D0;
                }
            }
            0x802B37D0 => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3868; return;
                } else {
                    cur_pc = 0x802B37DC;
                }
            }
            0x802B37DC => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3868; return;
                } else {
                    cur_pc = 0x802B37EC;
                }
            }
            0x802B37EC => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFE3AE)) as i32 as i64 as u64;
                n.r[23] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B3800u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                n.cycles = cyc; n.pc = 0x802A5ED0; return;
            }
            0x802B3800 => {
                cyc += 4;
                n.r[23] = n.r[8];
                n.r[1] = if (n.r[23] as i64) < (15i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3868; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B3810; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3810(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3810 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x9810u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x3u64;
                n.r[12] = 0x2u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B383Cu64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B383C => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x9810u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x3u64;
                n.r[12] = 0x3u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B3868u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B3868 => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFE3A4)) as i32 as i64 as u64;
                n.fpu_lwc1(0, n.r[21] as u32);
                n.r[31] = 0xFFFFFFFF802B387Cu64;
                n.r[3] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A7CB0; return;
            }
            0x802B387C => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B38F8; return;
                } else {
                    cur_pc = 0x802B3884;
                }
            }
            0x802B3884 => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC23)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B38BC; return;
                } else {
                    cur_pc = 0x802B3898;
                }
            }
            0x802B3898 => {
                cyc += 7;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x273C));
                n.fpu_s(1, 0, 0, 2);
                n.fpu_mtc1(2, 0u32);
                n.fpu_s(60, 0, 0, 2);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3944; return;
                } else {
                    cur_pc = 0x802B38B4;
                }
            }
            0x802B38B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3944; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B38BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b38bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B38BC => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xC1C)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                let b_taken = n.r[21] == 0u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802B38F8;
                } else {
                    cur_pc = 0x802B38D0;
                }
            }
            0x802B38D0 => {
                cyc += 8;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2738));
                n.r[1] = 0x3F800000u64;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_mtc1(2, n.r[1] as u32);
                n.fpu_s(62, 0, 0, 2);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B3944;
                } else {
                    cur_pc = 0x802B38F0;
                }
            }
            0x802B38F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 2, 0);
                if b_taken {
                    cur_pc = 0x802B3944;
                } else {
                    cur_pc = 0x802B38F8;
                }
            }
            0x802B38F8 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x2734));
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B3930;
                } else {
                    cur_pc = 0x802B3918;
                }
            }
            0x802B3918 => {
                cyc += 4;
                n.fpu_s(0, 0, 0, 2);
                n.fpu_s(62, 0, 0, 4);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B3944;
                } else {
                    cur_pc = 0x802B3928;
                }
            }
            0x802B3928 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_s(6, 0, 4, 0);
                if b_taken {
                    cur_pc = 0x802B3944;
                } else {
                    cur_pc = 0x802B3930;
                }
            }
            0x802B3930 => {
                cyc += 4;
                n.fpu_s(1, 0, 0, 2);
                n.fpu_s(60, 0, 0, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x802B3944;
                } else {
                    cur_pc = 0x802B3940;
                }
            }
            0x802B3940 => {
                cyc += 2;
                n.fpu_s(6, 0, 4, 0);
                cur_pc = 0x802B3944;
            }
            0x802B3944 => {
                cyc += 9;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFE3A4)) as i32 as i64 as u64;
                n.fpu_swc1(0, n.r[21] as u32);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.fpu_s(6, 0, 0, 0);
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802B3968u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3968(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3968 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xC15)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[10] as u32) as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE3AF)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                if b_taken {
                    cur_pc = 0x802B39D0;
                } else {
                    cur_pc = 0x802B3984;
                }
            }
            0x802B3984 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xC16)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[10] as u32) as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = if (n.r[9] as i64) < (50i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802B39E4;
                } else {
                    cur_pc = 0x802B3998;
                }
            }
            0x802B3998 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B39B8;
                } else {
                    cur_pc = 0x802B39A0;
                }
            }
            0x802B39A0 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (50i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B39F8; return;
                } else {
                    cur_pc = 0x802B39B0;
                }
            }
            0x802B39B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B39F8; return;
                } else {
                    cur_pc = 0x802B39B8;
                }
            }
            0x802B39B8 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (51i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B39F8; return;
                } else {
                    cur_pc = 0x802B39C8;
                }
            }
            0x802B39C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B39F8; return;
                } else {
                    cur_pc = 0x802B39D0;
                }
            }
            0x802B39D0 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFB)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B39F8; return;
                } else {
                    cur_pc = 0x802B39DC;
                }
            }
            0x802B39DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B39F8; return;
                } else {
                    cur_pc = 0x802B39E4;
                }
            }
            0x802B39E4 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (101i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B39F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B39F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b39f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B39F4 => {
                cyc += 2;
                n.r[9] = 0x64u64;
                cur_pc = 0x802B39F8;
            }
            0x802B39F8 => {
                cyc += 12;
                n.fpu_mtc1(2, n.r[9] as u32);
                n.r[1] = 0x42C80000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_w(32, 2, 2);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w8(n.r[8] as u32, n.r[9] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.fpu_s(3, 2, 2, 4);
                n.r[31] = 0xFFFFFFFF802B3A28u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802B3A28 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B3A50;
                } else {
                    cur_pc = 0x802B3A34;
                }
            }
            0x802B3A34 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B3A48u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B3A48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B3A64;
                } else {
                    cur_pc = 0x802B3A50;
                }
            }
            0x802B3A50 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B3A64u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802B3A64 => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802B3A70;
                } else {
                    cur_pc = 0x802B3A6C;
                }
            }
            0x802B3A6C => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B3A70;
            }
            0x802B3A70 => {
                cyc += 2;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3A94; return;
                } else {
                    cur_pc = 0x802B3A78;
                }
            }
            0x802B3A78 => {
                cyc += 6;
                n.r[3] = 0x1Eu64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3A94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B3A90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3a90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3A90 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802B3A90); return;
            }
            0x802B3A94 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFDFE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B3AA8u64;
                n.r[3] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802B3AA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3AB0u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802B3AB0 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1C4E)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3BA4; return;
                } else {
                    cur_pc = 0x802B3AC0;
                }
            }
            0x802B3AC0 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC1A)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802B3AE0;
                } else {
                    cur_pc = 0x802B3AD0;
                }
            }
            0x802B3AD0 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC1B)) as u64;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3BB0; return;
                } else {
                    cur_pc = 0x802B3AE0;
                }
            }
            0x802B3AE0 => {
                cyc += 5;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_sub(0x1C4F)) as i8 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3BB0; return;
                } else {
                    cur_pc = 0x802B3AF4;
                }
            }
            0x802B3AF4 => {
                cyc += 7;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C4F), n.r[21] as u8);
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_sub(0x1C4D)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3B34; return;
                } else {
                    cur_pc = 0x802B3B10;
                }
            }
            0x802B3B10 => {
                cyc += 9;
                n.r[21] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C4D), n.r[21] as u8);
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x8Du64;
                n.r[31] = 0xFFFFFFFF802B3B34u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFE388)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3b34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3B34 => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[21] = 0x1u64;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2314)) as i32 as i64 as u64;
                n.r[3] = n.r[21];
                n.r[31] = 0xFFFFFFFF802B3B50u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A05A4; return;
            }
            0x802B3B50 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x10000u64;
                n.r[9] = n.r[9] | 0x86A0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x37C0)) as i32 as i64 as u64;
                n.r[7] = 0x0u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0x3u64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802B3B7Cu64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802B3B7C => {
                cyc += 4;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (400i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B3B98;
                } else {
                    cur_pc = 0x802B3B8C;
                }
            }
            0x802B3B8C => {
                cyc += 3;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[21] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3C4C; return;
                } else {
                    cur_pc = 0x802B3B98;
                }
            }
            0x802B3B98 => {
                cyc += 3;
                n.r[21] = 0x190u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[21] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3C4C; return;
                } else {
                    cur_pc = 0x802B3BA4;
                }
            }
            0x802B3BA4 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C4E), n.r[9] as u8);
                cur_pc = 0x802B3BB0;
            }
            0x802B3BB0 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x1C78)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3BD0; return;
                } else {
                    cur_pc = 0x802B3BC0;
                }
            }
            0x802B3BC0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3BC8u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802B3BC8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x1C78), 0u32);
                n.cycles = cyc; n.pc = 0x802B3BD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3bd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3BD0 => {
                cyc += 12;
                n.r[21] = 0x78u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1C54), n.r[21] as u16);
                n.fpu_mtc1(2, 0u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0x0u64;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C4D), 0u64 as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2314)) as i32 as i64 as u64;
                n.r[3] = n.r[21];
                n.r[31] = 0xFFFFFFFF802B3C00u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A05A4; return;
            }
            0x802B3C00 => {
                cyc += 4;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (251i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B3C28;
                } else {
                    cur_pc = 0x802B3C10;
                }
            }
            0x802B3C10 => {
                cyc += 4;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFFFE7)) as i32 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (250i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B3C24;
                } else {
                    cur_pc = 0x802B3C20;
                }
            }
            0x802B3C20 => {
                cyc += 2;
                n.r[21] = 0xFAu64;
                cur_pc = 0x802B3C24;
            }
            0x802B3C24 => {
                cyc += 2;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[21] as u16);
                cur_pc = 0x802B3C28;
            }
            0x802B3C28 => {
                cyc += 6;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_sub(0x1C4F)) as i8 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (101i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802B3C44;
                } else {
                    cur_pc = 0x802B3C40;
                }
            }
            0x802B3C40 => {
                cyc += 2;
                n.r[21] = 0x64u64;
                cur_pc = 0x802B3C44;
            }
            0x802B3C44 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x1C4F), n.r[21] as u8);
                cur_pc = 0x802B3C4C;
            }
            0x802B3C4C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802B3C54u64;
                n.cycles = cyc; n.pc = 0x802B3C68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3c54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3C54 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B3C68 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0xB0), n.r[22]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xB8), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0xC0), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0xC8), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0xD0), n.r[26]);
                n.w64((n.r[29] as u32).wrapping_add(0xD8), n.r[27]);
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                cur_pc = 0x802B3CE8;
            }
            0x802B3CE8 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3D00; return;
                } else {
                    cur_pc = 0x802B3CF8;
                }
            }
            0x802B3CF8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = 0x32u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3D34; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B3D00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3d00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3D00 => {
                cyc += 4;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[22] = n.r8((n.r[22] as u32).wrapping_sub(0x1C4D)) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3DBC; return;
                } else {
                    cur_pc = 0x802B3D10;
                }
            }
            0x802B3D10 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x1C54)) as i16 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802B3D28;
                } else {
                    cur_pc = 0x802B3D24;
                }
            }
            0x802B3D24 => {
                cyc += 2;
                n.r[9] = 0x8u64;
                cur_pc = 0x802B3D28;
            }
            0x802B3D28 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1C54), n.r[9] as u16);
                cur_pc = 0x802B3D34;
            }
            0x802B3D34 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3DBC; return;
                } else {
                    cur_pc = 0x802B3D44;
                }
            }
            0x802B3D44 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.r[1] = if (n.r[22] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3DBC; return;
                } else {
                    cur_pc = 0x802B3D54;
                }
            }
            0x802B3D54 => {
                cyc += 3;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x9B)) as u64;
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3DBC; return;
                } else {
                    cur_pc = 0x802B3D60;
                }
            }
            0x802B3D60 => {
                cyc += 2;
                n.r[5] = n.r32((n.r[28] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B3D64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3d64(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3D64 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFE70u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x1C74)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFFFFFFFED4u64;
                n.r[4] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x1C6C)) as i32 as i64 as u64;
                n.r[6] = 0x190u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[8] = 0x4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF802B3DB8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.cycles = cyc; n.pc = 0x8027BE7C; return;
            }
            0x802B3DB8 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802B3DBC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3dbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3DBC => {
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
                cur_pc = 0x802B3E38;
            }
            0x802B3E38 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3e40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3E40 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFE398)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B3E84;
                } else {
                    cur_pc = 0x802B3E70;
                }
            }
            0x802B3E70 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE39C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B3E94;
                } else {
                    cur_pc = 0x802B3E84;
                }
            }
            0x802B3E84 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE3A0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802B3E94;
            }
            0x802B3E94 => {
                cyc += 15;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.r[22] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802B3ED0u64;
                n.r[23] = 0x2AF8u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802B3ED0 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B3EF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B3EE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3ee4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3EE4 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFE39C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802B3F00;
                } else {
                    cur_pc = 0x802B3EF4;
                }
            }
            0x802B3EF4 => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF803F0000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFE3A0)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802B3F00;
            }
            0x802B3F00 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE398)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFE38C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFE390)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFE394)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0x3u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B3F48u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802B3F48 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFE398)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802B3F68u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802B3F68 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802B3F78 => {
                cyc += 2;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.cycles = cyc; n.pc = 0x802B3F7C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3f7c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3F7C => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    cur_pc = 0x802B3FB8;
                } else {
                    cur_pc = 0x802B3F8C;
                }
            }
            0x802B3F8C => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802B3FB8;
                } else {
                    cur_pc = 0x802B3F9C;
                }
            }
            0x802B3F9C => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0x40200000u64;
                if b_taken {
                    cur_pc = 0x802B3FB8;
                } else {
                    cur_pc = 0x802B3FAC;
                }
            }
            0x802B3FAC => {
                cyc += 3;
                n.fpu_mtc1(2, n.r[1] as u32);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802B3FC4;
                } else {
                    cur_pc = 0x802B3FB8;
                }
            }
            0x802B3FB8 => {
                cyc += 4;
                n.r[1] = 0x41300000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                cur_pc = 0x802B3FC4;
            }
            0x802B3FC4 => {
                cyc += 11;
                n.r[14] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[14] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(3, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[19] = n.fpu_mfc1(0);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802b3ff0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802B3FF0 => {
                cyc += 22;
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
                n.r[3] = 0x3Cu64;
                n.fpu_swc1(0, n.r[2] as u32);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F6)) as i32 as i64 as u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFD3F7)) as i32 as i64 as u64;
                n.r[3] = 0x3u64;
                n.w8(n.r[2] as u32, n.r[3] as u8);
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802B406C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802B4048; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

