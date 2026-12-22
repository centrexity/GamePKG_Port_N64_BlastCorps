// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8020500C {
            if v_pc < 0x80204844 {
                if v_pc < 0x802043D8 {
                    if v_pc < 0x802041D8 {
                        if v_pc >= 0x80204000 && v_pc <= 0x80204080 { f_80204000(n); }
                        else                         if v_pc >= 0x80204098 && v_pc <= 0x802040F4 { f_80204098(n); }
                        else                         if v_pc >= 0x80204144 && v_pc <= 0x802041C8 { f_80204144(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802041D8 && v_pc <= 0x80204270 { f_802041d8(n); }
                        else                         if v_pc >= 0x8020427C && v_pc <= 0x8020431C { f_8020427c(n); }
                        else                         if v_pc >= 0x8020432C && v_pc <= 0x80204394 { f_8020432c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802045BC {
                        if v_pc >= 0x802043D8 && v_pc <= 0x8020446C { f_802043d8(n); }
                        else                         if v_pc >= 0x80204474 && v_pc <= 0x802044D4 { f_80204474(n); }
                        else                         if v_pc >= 0x80204518 && v_pc <= 0x8020459C { f_80204518(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802045BC && v_pc <= 0x80204648 { f_802045bc(n); }
                        else                         if v_pc >= 0x80204654 && v_pc <= 0x802046E4 { f_80204654(n); }
                        else                         if v_pc >= 0x802046F4 && v_pc <= 0x80204774 { f_802046f4(n); }
                        else                         if v_pc >= 0x802047AC && v_pc <= 0x8020483C { f_802047ac(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80204C50 {
                    if v_pc < 0x802049CC {
                        if v_pc >= 0x80204844 && v_pc <= 0x802048A8 { f_80204844(n); }
                        else                         if v_pc >= 0x802048B0 && v_pc <= 0x80204930 { f_802048b0(n); }
                        else                         if v_pc >= 0x80204948 && v_pc <= 0x802049B4 { f_80204948(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802049CC && v_pc <= 0x80204A58 { f_802049cc(n); }
                        else                         if v_pc >= 0x80204A68 && v_pc <= 0x80204AEC { f_80204a68(n); }
                        else                         if v_pc >= 0x80204B04 && v_pc <= 0x80204B8C { f_80204b04(n); }
                        else                         if v_pc >= 0x80204BA4 && v_pc <= 0x80204C48 { f_80204ba4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80204E04 {
                        if v_pc >= 0x80204C50 && v_pc <= 0x80204CCC { f_80204c50(n); }
                        else                         if v_pc >= 0x80204CE0 && v_pc <= 0x80204D4C { f_80204ce0(n); }
                        else                         if v_pc >= 0x80204D6C && v_pc <= 0x80204DD8 { f_80204d6c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80204E04 && v_pc <= 0x80204E5C { f_80204e04(n); }
                        else                         if v_pc >= 0x80204E84 && v_pc <= 0x80204EF0 { f_80204e84(n); }
                        else                         if v_pc >= 0x80204F18 && v_pc <= 0x80204F34 { f_80204f18(n); }
                        else                         if v_pc >= 0x80204F5C && v_pc <= 0x80204FF0 { f_80204f5c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8020581C {
                if v_pc < 0x80205424 {
                    if v_pc < 0x80205194 {
                        if v_pc >= 0x8020500C && v_pc <= 0x80205044 { f_8020500c(n); }
                        else                         if v_pc >= 0x8020506C && v_pc <= 0x802050E0 { f_8020506c(n); }
                        else                         if v_pc >= 0x802050F0 && v_pc <= 0x80205184 { f_802050f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80205194 && v_pc <= 0x80205228 { f_80205194(n); }
                        else                         if v_pc >= 0x8020522C && v_pc <= 0x802052CC { f_8020522c(n); }
                        else                         if v_pc >= 0x802052D0 && v_pc <= 0x80205350 { f_802052d0(n); }
                        else                         if v_pc >= 0x80205370 && v_pc <= 0x8020541C { f_80205370(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802055EC {
                        if v_pc >= 0x80205424 && v_pc <= 0x80205490 { f_80205424(n); }
                        else                         if v_pc >= 0x80205498 && v_pc <= 0x80205538 { f_80205498(n); }
                        else                         if v_pc >= 0x8020554C && v_pc <= 0x802055DC { f_8020554c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802055EC && v_pc <= 0x80205644 { f_802055ec(n); }
                        else                         if v_pc >= 0x80205670 && v_pc <= 0x80205700 { f_80205670(n); }
                        else                         if v_pc >= 0x8020570C && v_pc <= 0x80205790 { f_8020570c(n); }
                        else                         if v_pc >= 0x8020579C && v_pc <= 0x80205810 { f_8020579c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80205C60 {
                    if v_pc < 0x80205A04 {
                        if v_pc >= 0x8020581C && v_pc <= 0x802058B0 { f_8020581c(n); }
                        else                         if v_pc >= 0x802058BC && v_pc <= 0x80205950 { f_802058bc(n); }
                        else                         if v_pc >= 0x8020595C && v_pc <= 0x802059EC { f_8020595c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80205A04 && v_pc <= 0x80205A94 { f_80205a04(n); }
                        else                         if v_pc >= 0x80205AAC && v_pc <= 0x80205B34 { f_80205aac(n); }
                        else                         if v_pc >= 0x80205B3C && v_pc <= 0x80205BD0 { f_80205b3c(n); }
                        else                         if v_pc >= 0x80205BDC && v_pc <= 0x80205C2C { f_80205bdc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80205E2C {
                        if v_pc >= 0x80205C60 && v_pc <= 0x80205CEC { f_80205c60(n); }
                        else                         if v_pc >= 0x80205D0C && v_pc <= 0x80205D7C { f_80205d0c(n); }
                        else                         if v_pc >= 0x80205D84 && v_pc <= 0x80205E1C { f_80205d84(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80205E2C && v_pc <= 0x80205EC0 { f_80205e2c(n); }
                        else                         if v_pc >= 0x80205EC4 && v_pc <= 0x80205F54 { f_80205ec4(n); }
                        else                         if v_pc >= 0x80205F6C && v_pc <= 0x80205FE4 { f_80205f6c(n); }
                        else                         if v_pc >= 0x80205FF8 && v_pc <= 0x80205FF8 { f_80205ff8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x80204000 || nxt > 0x80205FF8 { return; }
    }
}

pub fn f_80204000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204000 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[15] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x80204034;
                } else {
                    cur_pc = 0x80204010;
                }
            }
            0x80204010 => {
                cyc += 3;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80204028;
                } else {
                    cur_pc = 0x8020401C;
                }
            }
            0x8020401C => {
                cyc += 3;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x80204034;
                } else {
                    cur_pc = 0x80204028;
                }
            }
            0x80204028 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[14] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                cur_pc = 0x80204034;
            }
            0x80204034 => {
                cyc += 5;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x25)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80204060;
                } else {
                    cur_pc = 0x80204048;
                }
            }
            0x80204048 => {
                cyc += 4;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    cur_pc = 0x80204060;
                } else {
                    cur_pc = 0x80204058;
                }
            }
            0x80204058 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802041C8; return;
                } else {
                    cur_pc = 0x80204060;
                }
            }
            0x80204060 => {
                cyc += 8;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = n.r16(n.r[15] as u32) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.w16(n.r[24] as u32, n.r[1] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204098; return;
                } else {
                    cur_pc = 0x80204080;
                }
            }
            0x80204080 => {
                cyc += 7;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = 0x3u64;
                n.r[12] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16(n.r[13] as u32, n.r[14] as u16);
                n.cycles = cyc; n.pc = 0x80204098; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204098(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204098 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802040ACu64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.cycles = cyc; n.pc = 0x802041D8; return;
            }
            0x802040AC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x802040C4;
                } else {
                    cur_pc = 0x802040BC;
                }
            }
            0x802040BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802041C8; return;
                } else {
                    cur_pc = 0x802040C4;
                }
            }
            0x802040C4 => {
                cyc += 4;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x802040DC;
                } else {
                    cur_pc = 0x802040D4;
                }
            }
            0x802040D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802041C8; return;
                } else {
                    cur_pc = 0x802040DC;
                }
            }
            0x802040DC => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[9] = n.r32((n.r[10] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204184; return;
                } else {
                    cur_pc = 0x802040F4;
                }
            }
            0x802040F4 => {
                cyc += 20;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x25)) as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u16);
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r16(n.r[25] as u32) as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.w16(n.r[8] as u32, n.r[1] as u16);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x21)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16(n.r[12] as u32, n.r[15] as u16);
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x21)) as u64;
                n.r[31] = 0xFFFFFFFF80204144u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802041D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204144 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8020415C;
                } else {
                    cur_pc = 0x80204154;
                }
            }
            0x80204154 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[13];
                if b_taken {
                    cur_pc = 0x802041C8;
                } else {
                    cur_pc = 0x8020415C;
                }
            }
            0x8020415C => {
                cyc += 4;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                let b_taken = n.r[24] != n.r[8];
                if b_taken {
                    cur_pc = 0x80204184;
                } else {
                    cur_pc = 0x8020416C;
                }
            }
            0x8020416C => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802040F4; return;
                } else {
                    cur_pc = 0x80204184;
                }
            }
            0x80204184 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802041B4;
                } else {
                    cur_pc = 0x8020419C;
                }
            }
            0x8020419C => {
                cyc += 7;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x25)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = 0x3u64;
                n.r[8] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, n.r[12] as u16);
                cur_pc = 0x802041B4;
            }
            0x802041B4 => {
                cyc += 6;
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = n.r16(n.r[11] as u32) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[2] = 0u64;
                n.w16(n.r[25] as u32, n.r[1] as u16);
                cur_pc = 0x802041C8;
            }
            0x802041C8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802041d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802041D8 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[7] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x4F)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.w8((n.r[15] as u32).wrapping_add(0x65), n.r[14] as u8);
                n.r[31] = 0xFFFFFFFF80204208u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80204208 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80204220;
                } else {
                    cur_pc = 0x80204218;
                }
            }
            0x80204218 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802042B8; return;
                } else {
                    cur_pc = 0x80204220;
                }
            }
            0x80204220 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                cur_pc = 0x80204224;
            }
            0x80204224 => {
                cyc += 9;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204248u64;
                n.r[6] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80204248 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x80204270;
                } else {
                    cur_pc = 0x80204258;
                }
            }
            0x80204258 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80204268u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80204268 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802042B8; return;
                } else {
                    cur_pc = 0x80204270;
                }
            }
            0x80204270 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020427Cu64;
                n.r[5] = 0x20u64;
                n.cycles = cyc; n.pc = 0x80205860; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020427c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020427C => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[13] as u32) as u64;
                n.r[15] = ((n.r[2] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16(n.r[13] as u32, n.r[15] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204224; return;
                } else {
                    cur_pc = 0x802042A0;
                }
            }
            0x802042A0 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802042B0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x802042B0 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[2] as u32);
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                cur_pc = 0x802042B8;
            }
            0x802042B8 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802042D0 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.r[1] = if (n.r[14] as i64) < (65i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[7] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                if b_taken {
                    cur_pc = 0x80204300;
                } else {
                    cur_pc = 0x802042F8;
                }
            }
            0x802042F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802043FC; return;
                } else {
                    cur_pc = 0x80204300;
                }
            }
            0x80204300 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802043F8; return;
                } else {
                    cur_pc = 0x8020430C;
                }
            }
            0x8020430C => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[31] = 0xFFFFFFFF8020431Cu64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204C10; return;
            }
            0x8020431C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204334; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8020432C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020432c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020432C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802043FC; return;
                } else {
                    cur_pc = 0x80204334;
                }
            }
            0x80204334 => {
                cyc += 16;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x47), n.r[10] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[12] as u32);
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x6594)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x6590)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80204374u64;
                n.r[5] = 0x2EE0u64;
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            0x80204374 => {
                cyc += 8;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.r[7] = 0xF0000u64;
                n.r[7] = n.r[7] | 0x4240u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204394u64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x80204394 => {
                cyc += 17;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFF2C0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFF2A8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF288)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF802043D8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802DABA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802043d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802043D8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2A8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802043ECu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802043EC => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020430C; return;
                } else {
                    cur_pc = 0x802043F8;
                }
            }
            0x802043F8 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                cur_pc = 0x802043FC;
            }
            0x802043FC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80204410 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.r[1] = if (n.r[14] as i64) < (65i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[7] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                if b_taken {
                    cur_pc = 0x80204440;
                } else {
                    cur_pc = 0x80204438;
                }
            }
            0x80204438 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020453C; return;
                } else {
                    cur_pc = 0x80204440;
                }
            }
            0x80204440 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204538; return;
                } else {
                    cur_pc = 0x8020444C;
                }
            }
            0x8020444C => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[31] = 0xFFFFFFFF8020445Cu64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802050F0; return;
            }
            0x8020445C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204474; return;
                } else {
                    cur_pc = 0x8020446C;
                }
            }
            0x8020446C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020453C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80204474; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204474(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204474 => {
                cyc += 16;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x47)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80300000u64;
                n.r[7] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[8] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x47), n.r[10] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[12] as u32);
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x6594)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x6590)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802044B4u64;
                n.r[5] = 0x2EE0u64;
                n.cycles = cyc; n.pc = 0x802D4CB8; return;
            }
            0x802044B4 => {
                cyc += 8;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[3] as u32);
                n.r[7] = 0xF0000u64;
                n.r[7] = n.r[7] | 0x4240u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802044D4u64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4BB8; return;
            }
            0x802044D4 => {
                cyc += 17;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFF2C0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFF2A8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[2] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF288)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF80204518u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x802DABA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204518(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204518 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF2A8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8020452Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x8020452C => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020444C; return;
                } else {
                    cur_pc = 0x80204538;
                }
            }
            0x80204538 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                cur_pc = 0x8020453C;
            }
            0x8020453C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80204550 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.r[31] = 0xFFFFFFFF80204574u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206130; return;
            }
            0x80204574 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x80204588;
                } else {
                    cur_pc = 0x80204580;
                }
            }
            0x80204580 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802046F4; return;
                } else {
                    cur_pc = 0x80204588;
                }
            }
            0x80204588 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802046E4; return;
                } else {
                    cur_pc = 0x8020459C;
                }
            }
            0x8020459C => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802045BCu64;
                n.r[6] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802045bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802045BC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802045D4;
                } else {
                    cur_pc = 0x802045CC;
                }
            }
            0x802045CC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802046F4; return;
                } else {
                    cur_pc = 0x802045D4;
                }
            }
            0x802045D4 => {
                cyc += 4;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x4E)) as u64;
                let b_taken = n.r[10] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802046C4; return;
                } else {
                    cur_pc = 0x802045E4;
                }
            }
            0x802045E4 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802046C4; return;
                } else {
                    cur_pc = 0x802045F4;
                }
            }
            0x802045F4 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80204648;
                } else {
                    cur_pc = 0x80204604;
                }
            }
            0x80204604 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                cur_pc = 0x80204608;
            }
            0x80204608 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[25] as u32) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x30)) as u64;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    cur_pc = 0x80204634;
                } else {
                    cur_pc = 0x80204628;
                }
            }
            0x80204628 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x80204648;
                } else {
                    cur_pc = 0x80204634;
                }
            }
            0x80204634 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80204608; return; }
                    cur_pc = 0x80204608;
                } else {
                    cur_pc = 0x80204648;
                }
            }
            0x80204648 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802046A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80204654; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204654(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204654 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x802046A4;
                } else {
                    cur_pc = 0x80204660;
                }
            }
            0x80204660 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                cur_pc = 0x80204664;
            }
            0x80204664 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[24] as u32) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x2C)) as u64;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    cur_pc = 0x80204690;
                } else {
                    cur_pc = 0x80204684;
                }
            }
            0x80204684 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x802046A4;
                } else {
                    cur_pc = 0x80204690;
                }
            }
            0x80204690 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80204664; return; }
                    cur_pc = 0x80204664;
                } else {
                    cur_pc = 0x802046A4;
                }
            }
            0x802046A4 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802046C4;
                } else {
                    cur_pc = 0x802046B0;
                }
            }
            0x802046B0 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.w32(n.r[15] as u32, n.r[14] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802046F4; return;
                } else {
                    cur_pc = 0x802046C4;
                }
            }
            0x802046C4 => {
                cyc += 8;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020459C; return;
                } else {
                    cur_pc = 0x802046E4;
                }
            }
            0x802046E4 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[2] = 0x5u64;
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802046F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802046f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802046F4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80204710 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.r[25] = n.r8(n.r[24] as u32) as u64;
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                let b_taken = n.r[15] == n.r[25];
                if b_taken {
                    cur_pc = 0x80204774;
                } else {
                    cur_pc = 0x80204740;
                }
            }
            0x80204740 => {
                cyc += 7;
                n.w8(n.r[14] as u32, n.r[25] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF8020475Cu64;
                n.r[7] = n.r8(n.r[8] as u32) as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            0x8020475C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80204774;
                } else {
                    cur_pc = 0x8020476C;
                }
            }
            0x8020476C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802047FC; return;
                } else {
                    cur_pc = 0x80204774;
                }
            }
            0x80204774 => {
                cyc += 14;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x1)) as u64;
                n.r[13] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r16(n.r[24] as u32) as u64;
                n.w16(n.r[10] as u32, n.r[1] as u16);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[9] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[14] as u32) as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802047D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802047AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802047ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802047AC => {
                cyc += 5;
                n.r[11] = n.r8(n.r[14] as u32) as u64;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x64)) as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802047D4;
                } else {
                    cur_pc = 0x802047C0;
                }
            }
            0x802047C0 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x1)) as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                n.r[1] = if (n.r[15] as i64) < (128i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802047D4;
                } else {
                    cur_pc = 0x802047CC;
                }
            }
            0x802047CC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802047F8;
                } else {
                    cur_pc = 0x802047D4;
                }
            }
            0x802047D4 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[24] = n.r16(n.r[10] as u32) as u64;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x802047F0;
                } else {
                    cur_pc = 0x802047E8;
                }
            }
            0x802047E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    cur_pc = 0x802047FC;
                } else {
                    cur_pc = 0x802047F0;
                }
            }
            0x802047F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x3u64;
                if b_taken {
                    cur_pc = 0x802047FC;
                } else {
                    cur_pc = 0x802047F8;
                }
            }
            0x802047F8 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802047FC;
            }
            0x802047FC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8020480C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEA8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x158), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x15C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x160), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x164), n.r[7] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204844; return;
                } else {
                    cur_pc = 0x8020483C;
                }
            }
            0x8020483C => {
                cyc += 2;
                let b_taken = (n.r[14] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020484C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80204844; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204844(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204844 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x8020484C;
                }
            }
            0x8020484C => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80204864;
                } else {
                    cur_pc = 0x80204858;
                }
            }
            0x80204858 => {
                cyc += 3;
                n.r[8] = n.r[25] & 0x1Fu64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8020486C;
                } else {
                    cur_pc = 0x80204864;
                }
            }
            0x80204864 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x8020486C;
                }
            }
            0x8020486C => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) < 0;
                if b_taken {
                    cur_pc = 0x80204884;
                } else {
                    cur_pc = 0x80204878;
                }
            }
            0x80204878 => {
                cyc += 3;
                n.r[10] = n.r[9] & 0x1Fu64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8020488C;
                } else {
                    cur_pc = 0x80204884;
                }
            }
            0x80204884 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x8020488C;
                }
            }
            0x8020488C => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[13] = n.r[12] & 0x1u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802048A8;
                } else {
                    cur_pc = 0x802048A0;
                }
            }
            0x802048A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x802048A8;
                }
            }
            0x802048A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802048B0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206130; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802048b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802048B0 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x802048C4;
                } else {
                    cur_pc = 0x802048BC;
                }
            }
            0x802048BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x802048C4;
                }
            }
            0x802048C4 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802048F8;
                } else {
                    cur_pc = 0x802048D4;
                }
            }
            0x802048D4 => {
                cyc += 3;
                n.w8((n.r[15] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802048E0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x802048E0 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802048F8;
                } else {
                    cur_pc = 0x802048F0;
                }
            }
            0x802048F0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x802048F8;
                }
            }
            0x802048F8 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204918u64;
                n.r[6] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80204918 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x80204930;
                } else {
                    cur_pc = 0x80204928;
                }
            }
            0x80204928 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x80204930;
                }
            }
            0x80204930 => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x13A)) as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204970; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80204948; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204948(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204948 => {
                cyc += 5;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x13A)) as u64;
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x64)) as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80204970;
                } else {
                    cur_pc = 0x8020495C;
                }
            }
            0x8020495C => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x13B)) as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                n.r[1] = if (n.r[14] as i64) < (128i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80204970;
                } else {
                    cur_pc = 0x80204968;
                }
            }
            0x80204968 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80204990;
                } else {
                    cur_pc = 0x80204970;
                }
            }
            0x80204970 => {
                cyc += 4;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x13A)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x80204988;
                } else {
                    cur_pc = 0x80204980;
                }
            }
            0x80204980 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x80204988;
                }
            }
            0x80204988 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x80204990;
                }
            }
            0x80204990 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x163)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802049B4;
                } else {
                    cur_pc = 0x8020499C;
                }
            }
            0x8020499C => {
                cyc += 4;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x13C)) as u64;
                n.r[10] = n.r[9] & 0x2u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x802049B4;
                } else {
                    cur_pc = 0x802049AC;
                }
            }
            0x802049AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x6u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x802049B4;
                }
            }
            0x802049B4 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x164)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x13A)) as u64;
                n.r[11] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x23), n.r[11] as u8);
                let b_taken = (n.r[13] as i64) >= 0;
                n.r[12] = ((n.r[13] as i32) >> 5) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802049D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802049CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802049cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802049CC => {
                cyc += 3;
                n.r[1] = ((n.r[13] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[12] = ((n.r[1] as i32) >> 5) as i64 as u64;
                cur_pc = 0x802049D4;
            }
            0x802049D4 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u16);
                n.r[1] = if (n.r[15] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80204A34;
                } else {
                    cur_pc = 0x802049EC;
                }
            }
            0x802049EC => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x23)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204A00u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204710; return;
            }
            0x80204A00 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80204A18;
                } else {
                    cur_pc = 0x80204A10;
                }
            }
            0x80204A10 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x80204A18;
                }
            }
            0x80204A18 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802049EC; return; }
                    cur_pc = 0x802049EC;
                } else {
                    cur_pc = 0x80204A34;
                }
            }
            0x80204A34 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x168)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x16C)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[11] = ((n.r[10] as i32) >> 5) as i64 as u64;
                if b_taken {
                    cur_pc = 0x80204A4C;
                } else {
                    cur_pc = 0x80204A44;
                }
            }
            0x80204A44 => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[11] = ((n.r[1] as i32) >> 5) as i64 as u64;
                cur_pc = 0x80204A4C;
            }
            0x80204A4C => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[11] as u32);
                let b_taken = (n.r[11] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204B6C; return;
                } else {
                    cur_pc = 0x80204A58;
                }
            }
            0x80204A58 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204A98; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80204A68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204a68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204A68 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x23)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204A7Cu64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204710; return;
            }
            0x80204A7C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80204A94;
                } else {
                    cur_pc = 0x80204A8C;
                }
            }
            0x80204A8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x80204A94;
                }
            }
            0x80204A94 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                cur_pc = 0x80204A98;
            }
            0x80204A98 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x30)) as u64;
                n.r[14] = n.r8((n.r[15] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[14] == n.r[25];
                if b_taken {
                    cur_pc = 0x80204AD0;
                } else {
                    cur_pc = 0x80204AAC;
                }
            }
            0x80204AAC => {
                cyc += 3;
                n.w8((n.r[15] as u32).wrapping_add(0x65), n.r[25] as u8);
                n.r[31] = 0xFFFFFFFF80204AB8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80204AB8 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80204AD0;
                } else {
                    cur_pc = 0x80204AC8;
                }
            }
            0x80204AC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x80204AD0;
                }
            }
            0x80204AD0 => {
                cyc += 7;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x31)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x163)) as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204B0C; return;
                } else {
                    cur_pc = 0x80204AEC;
                }
            }
            0x80204AEC => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[6] = n.r[11] & 0xFFFFu64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204B04u64;
                n.r[5] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204b04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204B04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                if b_taken {
                    cur_pc = 0x80204B2C;
                } else {
                    cur_pc = 0x80204B0C;
                }
            }
            0x80204B0C => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[29] as u32).wrapping_add(0x20)) as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204B28u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x80204B28 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                cur_pc = 0x80204B2C;
            }
            0x80204B2C => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80204B40;
                } else {
                    cur_pc = 0x80204B38;
                }
            }
            0x80204B38 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BFC; return;
                } else {
                    cur_pc = 0x80204B40;
                }
            }
            0x80204B40 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                let b_taken = (n.r[24] as i64) > 0;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204A58; return;
                } else {
                    cur_pc = 0x80204B6C;
                }
            }
            0x80204B6C => {
                cyc += 4;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x163)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BF8; return;
                } else {
                    cur_pc = 0x80204B7C;
                }
            }
            0x80204B7C => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x13C)) as u64;
                n.r[25] = n.r[14] & 0x2u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204BF8; return;
                } else {
                    cur_pc = 0x80204B8C;
                }
            }
            0x80204B8C => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[15] = n.r[14] | 0x2u64;
                n.w8((n.r[29] as u32).wrapping_add(0x13C), n.r[15] as u8);
                n.w8((n.r[8] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80204BA4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204ba4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204BA4 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80204BBC;
                } else {
                    cur_pc = 0x80204BB4;
                }
            }
            0x80204BB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[9];
                if b_taken {
                    cur_pc = 0x80204BFC;
                } else {
                    cur_pc = 0x80204BBC;
                }
            }
            0x80204BBC => {
                cyc += 9;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x15C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x134)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[31] = 0xFFFFFFFF80204BE0u64;
                n.r[6] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x80204BE0 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80204BF8;
                } else {
                    cur_pc = 0x80204BF0;
                }
            }
            0x80204BF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    cur_pc = 0x80204BFC;
                } else {
                    cur_pc = 0x80204BF8;
                }
            }
            0x80204BF8 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80204BFC;
            }
            0x80204BFC => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80204C10 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (65i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80204C48;
                } else {
                    cur_pc = 0x80204C40;
                }
            }
            0x80204C40 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204DB0; return;
                } else {
                    cur_pc = 0x80204C48;
                }
            }
            0x80204C48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80204C50u64;
                n.cycles = cyc; n.pc = 0x802E2860; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204c50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204C50 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204C5Cu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204ECC; return;
            }
            0x80204C5C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80204C7C;
                } else {
                    cur_pc = 0x80204C6C;
                }
            }
            0x80204C6C => {
                cyc += 4;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x1C)) as u64;
                n.r[1] = 0x8000u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    cur_pc = 0x80204C84;
                } else {
                    cur_pc = 0x80204C7C;
                }
            }
            0x80204C7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80204DB0; return;
                } else {
                    cur_pc = 0x80204C84;
                }
            }
            0x80204C84 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x1E)) as u64;
                n.r[9] = n.r[8] & 0x80u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80204CB0;
                } else {
                    cur_pc = 0x80204C94;
                }
            }
            0x80204C94 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204CA0u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204ECC; return;
            }
            0x80204CA0 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x1E)) as u64;
                n.r[11] = n.r[10] & 0x80u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80204C94; return; }
                    cur_pc = 0x80204C94;
                } else {
                    cur_pc = 0x80204CB0;
                }
            }
            0x80204CB0 => {
                cyc += 3;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[31] = 0xFFFFFFFF80204CBCu64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204DC0; return;
            }
            0x80204CBC => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204CCCu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80204CCC => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80204CE0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204ce0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204CE0 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x80204CE4;
            }
            0x80204CE4 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5450), n.r[12] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80204CE4; return; }
                    cur_pc = 0x80204CE4;
                } else {
                    cur_pc = 0x80204D10;
                }
            }
            0x80204D10 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5414), 0u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204D28u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80204D28 => {
                cyc += 8;
                n.r[25] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.w8((n.r[1] as u32).wrapping_sub(0xD80), n.r[25] as u8);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80204D48u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80204D48 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x80204D4C;
            }
            0x80204D4C => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (4i64) { 1 } else { 0 };
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80204D4C; return; }
                    cur_pc = 0x80204D4C;
                } else {
                    n.cycles = cyc; n.pc = 0x80204D6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204d6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204D6C => {
                cyc += 16;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = n.lwl(n.r[1], n.r[12] as u32);
                n.r[1] = n.lwr(n.r[1], (n.r[12] as u32).wrapping_add(0x3));
                n.w32(n.r[13] as u32, n.r[1] as u32);
                n.r[15] = n.lwl(n.r[15], (n.r[12] as u32).wrapping_add(0x4));
                n.r[15] = n.lwr(n.r[15], (n.r[12] as u32).wrapping_add(0x7));
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[1] = n.lwl(n.r[1], (n.r[12] as u32).wrapping_add(0x8));
                n.r[1] = n.lwr(n.r[1], (n.r[12] as u32).wrapping_add(0xB));
                n.w32((n.r[13] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x21)) as u64;
                n.r[25] = n.r[24] & 0xC0u64;
                n.r[8] = ((n.r[25] as i32) >> 4) as i64 as u64;
                n.r[31] = 0xFFFFFFFF80204DACu64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x80204DAC => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                cur_pc = 0x80204DB0;
            }
            0x80204DB0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80204DC0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80204DD8;
            }
            0x80204DD8 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5450), n.r[15] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80204DD8; return; }
                    cur_pc = 0x80204DD8;
                } else {
                    n.cycles = cyc; n.pc = 0x80204E04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204e04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204E04 => {
                cyc += 12;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = 0xAu64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x5u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5414), n.r[10] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x8), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x9), n.r[12] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0xA), n.r[13] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0xB), n.r[4] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80204E30;
            }
            0x80204E30 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r8(n.r[5] as u32) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0xC), n.r[14] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80204E30; return; }
                    cur_pc = 0x80204E30;
                } else {
                    cur_pc = 0x80204E58;
                }
            }
            0x80204E58 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80204E5C;
            }
            0x80204E5C => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (4i64) { 1 } else { 0 };
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[13] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80204E5C; return; }
                    cur_pc = 0x80204E5C;
                } else {
                    n.cycles = cyc; n.pc = 0x80204E84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204e84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204E84 => {
                cyc += 18;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = 0xFEu64;
                n.swl(n.r[14] as u32, n.r[1] as u32);
                n.swr((n.r[14] as u32).wrapping_add(0x3), n.r[1] as u32);
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.swl((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.swr((n.r[14] as u32).wrapping_add(0x7), n.r[25] as u32);
                n.r[1] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.swl((n.r[14] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.swr((n.r[14] as u32).wrapping_add(0xB), n.r[1] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[9] as u32);
                n.w8(n.r[9] as u32, n.r[10] as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80204ECC => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                cur_pc = 0x80204EF0;
            }
            0x80204EF0 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5450), 0u32);
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80204EF0; return; }
                    cur_pc = 0x80204EF0;
                } else {
                    n.cycles = cyc; n.pc = 0x80204F18; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204f18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204F18 => {
                cyc += 8;
                n.r[10] = 0xFFFFFFFF80220000u64;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5414), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                cur_pc = 0x80204F34;
            }
            0x80204F34 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w8(n.r[11] as u32, 0u64 as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (4i64) { 1 } else { 0 };
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80204F34; return; }
                    cur_pc = 0x80204F34;
                } else {
                    n.cycles = cyc; n.pc = 0x80204F5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80204f5c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80204F5C => {
                cyc += 32;
                n.r[24] = 0xFFu64;
                n.r[25] = 0x1u64;
                n.r[8] = 0x3u64;
                n.r[9] = 0xFFu64;
                n.r[10] = 0xFFu64;
                n.r[11] = 0xFFu64;
                n.r[12] = 0xFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1D), n.r[25] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1E), n.r[8] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1F), 0u64 as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x21), n.r[10] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x22), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x23), n.r[12] as u8);
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0xFEu64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.swl(n.r[13] as u32, n.r[1] as u32);
                n.swr((n.r[13] as u32).wrapping_add(0x3), n.r[1] as u32);
                n.r[25] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.r[4] = 0x1u64;
                n.swl((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.swr((n.r[13] as u32).wrapping_add(0x7), n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF80204FDCu64;
                n.w8(n.r[9] as u32, n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80204FDC => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80204FF0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80204FF0 => {
                cyc += 7;
                n.r[11] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0xD80), n.r[11] as u8);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8020500Cu64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020500c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020500C => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80205020u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80205020 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80205034;
                } else {
                    cur_pc = 0x8020502C;
                }
            }
            0x8020502C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802050E0; return;
                } else {
                    cur_pc = 0x80205034;
                }
            }
            0x80205034 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80220000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                cur_pc = 0x80205044;
            }
            0x80205044 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, 0u64 as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (4i64) { 1 } else { 0 };
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205044; return; }
                    cur_pc = 0x80205044;
                } else {
                    n.cycles = cyc; n.pc = 0x8020506C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020506c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020506C => {
                cyc += 26;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = n.lwl(n.r[1], n.r[9] as u32);
                n.r[1] = n.lwr(n.r[1], (n.r[9] as u32).wrapping_add(0x3));
                n.w32(n.r[10] as u32, n.r[1] as u32);
                n.r[12] = n.lwl(n.r[12], (n.r[9] as u32).wrapping_add(0x4));
                n.r[12] = n.lwr(n.r[12], (n.r[9] as u32).wrapping_add(0x7));
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x1E)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = n.r[24] & 0xC0u64;
                n.r[13] = ((n.r[15] as i32) >> 4) as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x3), n.r[13] as u8);
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x21)) as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x20)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = n.r[8] | n.r[11];
                n.w16(n.r[9] as u32, n.r[10] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x22)) as u64;
                n.w8((n.r[24] as u32).wrapping_add(0x2), n.r[12] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[15] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802050DC;
                } else {
                    cur_pc = 0x802050D4;
                }
            }
            0x802050D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[13];
                if b_taken {
                    cur_pc = 0x802050E0;
                } else {
                    cur_pc = 0x802050DC;
                }
            }
            0x802050DC => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802050E0;
            }
            0x802050E0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802050f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802050F0 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (65i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x8020512C;
                } else {
                    cur_pc = 0x80205124;
                }
            }
            0x80205124 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802052D0; return;
                } else {
                    cur_pc = 0x8020512C;
                }
            }
            0x8020512C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80205134u64;
                n.cycles = cyc; n.pc = 0x802E2860; return;
            }
            0x80205134 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205140u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204ECC; return;
            }
            0x80205140 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x80205160;
                } else {
                    cur_pc = 0x80205150;
                }
            }
            0x80205150 => {
                cyc += 4;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as u64;
                n.r[1] = 0x8000u64;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    cur_pc = 0x80205168;
                } else {
                    cur_pc = 0x80205160;
                }
            }
            0x80205160 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x8u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802052D0; return;
                } else {
                    cur_pc = 0x80205168;
                }
            }
            0x80205168 => {
                cyc += 4;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x2A)) as u64;
                n.r[9] = n.r[8] & 0x80u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205194; return;
                } else {
                    cur_pc = 0x80205178;
                }
            }
            0x80205178 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205184u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80204ECC; return;
            }
            0x80205184 => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2A)) as u64;
                n.r[11] = n.r[10] & 0x80u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205178; return; }
                    cur_pc = 0x80205178;
                } else {
                    n.cycles = cyc; n.pc = 0x80205194; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205194(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205194 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8020519Cu64;
                n.r[4] = n.r8((n.r[29] as u32).wrapping_add(0x3F)) as u64;
                n.cycles = cyc; n.pc = 0x802052E0; return;
            }
            0x8020519C => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802051ACu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x802051AC => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF802051C0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x802051C0 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x802051C4;
            }
            0x802051C4 => {
                cyc += 11;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5450), n.r[12] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802051C4; return; }
                    cur_pc = 0x802051C4;
                } else {
                    cur_pc = 0x802051F0;
                }
            }
            0x802051F0 => {
                cyc += 6;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF80220000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5414), 0u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205208u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x802E2760; return;
            }
            0x80205208 => {
                cyc += 8;
                n.r[25] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[2] as u32);
                n.w8((n.r[1] as u32).wrapping_sub(0xD80), n.r[25] as u8);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80205228u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80205228 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.cycles = cyc; n.pc = 0x8020522C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020522c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020522C => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (4i64) { 1 } else { 0 };
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8020522C; return; }
                    cur_pc = 0x8020522C;
                } else {
                    cur_pc = 0x8020524C;
                }
            }
            0x8020524C => {
                cyc += 16;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = n.lwl(n.r[1], n.r[12] as u32);
                n.r[1] = n.lwr(n.r[1], (n.r[12] as u32).wrapping_add(0x3));
                n.w32(n.r[13] as u32, n.r[1] as u32);
                n.r[15] = n.lwl(n.r[15], (n.r[12] as u32).wrapping_add(0x4));
                n.r[15] = n.lwr(n.r[15], (n.r[12] as u32).wrapping_add(0x7));
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[1] = n.lwl(n.r[1], (n.r[12] as u32).wrapping_add(0x8));
                n.r[1] = n.lwr(n.r[1], (n.r[12] as u32).wrapping_add(0xB));
                n.w32((n.r[13] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x1D)) as u64;
                n.r[25] = n.r[24] & 0xC0u64;
                n.r[8] = ((n.r[25] as i32) >> 4) as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x802052C4;
                } else {
                    cur_pc = 0x8020528C;
                }
            }
            0x8020528C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                cur_pc = 0x80205290;
            }
            0x80205290 => {
                cyc += 13;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x20)) as u64;
                n.w8(n.r[11] as u32, n.r[10] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (8i64) { 1 } else { 0 };
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205290; return; }
                    cur_pc = 0x80205290;
                } else {
                    cur_pc = 0x802052C4;
                }
            }
            0x802052C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802052CCu64;
                n.cycles = cyc; n.pc = 0x802E28A4; return;
            }
            0x802052CC => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802052D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802052d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802052D0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802052E0 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80220000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFABB0)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x802052F8;
            }
            0x802052F8 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5450), n.r[15] as u32);
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802052F8; return; }
                    cur_pc = 0x802052F8;
                } else {
                    cur_pc = 0x80205324;
                }
            }
            0x80205324 => {
                cyc += 12;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[11] = 0x2u64;
                n.r[12] = 0x8u64;
                n.r[13] = 0x4u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x5414), n.r[10] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x8), n.r[11] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x9), n.r[12] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0xA), n.r[13] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0xB), n.r[4] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80205350;
            }
            0x80205350 => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0xC), 0u64 as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205350; return; }
                    cur_pc = 0x80205350;
                } else {
                    n.cycles = cyc; n.pc = 0x80205370; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205370(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205370 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x4), 0u32);
                cur_pc = 0x80205374;
            }
            0x80205374 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w8(n.r[8] as u32, 0u64 as u8);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[12] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205374; return; }
                    cur_pc = 0x80205374;
                } else {
                    cur_pc = 0x8020539C;
                }
            }
            0x8020539C => {
                cyc += 18;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[9] = 0xFEu64;
                n.swl(n.r[13] as u32, n.r[1] as u32);
                n.swr((n.r[13] as u32).wrapping_add(0x3), n.r[1] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.swl((n.r[13] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.swr((n.r[13] as u32).wrapping_add(0x7), n.r[15] as u32);
                n.r[1] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.swl((n.r[13] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.swr((n.r[13] as u32).wrapping_add(0xB), n.r[1] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.w8(n.r[8] as u32, n.r[9] as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802053F0 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFEB0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x150), n.r[4] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x154), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x158), n.r[6] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[15] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205424; return;
                } else {
                    cur_pc = 0x8020541C;
                }
            }
            0x8020541C => {
                cyc += 2;
                let b_taken = (n.r[14] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020542C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80205424; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205424(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205424 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802056D0; return;
                } else {
                    cur_pc = 0x8020542C;
                }
            }
            0x8020542C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0x1u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x80205448;
                } else {
                    cur_pc = 0x80205440;
                }
            }
            0x80205440 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802056D0; return;
                } else {
                    cur_pc = 0x80205448;
                }
            }
            0x80205448 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80205450u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206130; return;
            }
            0x80205450 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    cur_pc = 0x80205464;
                } else {
                    cur_pc = 0x8020545C;
                }
            }
            0x8020545C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802056D0; return;
                } else {
                    cur_pc = 0x80205464;
                }
            }
            0x80205464 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205498; return;
                } else {
                    cur_pc = 0x80205474;
                }
            }
            0x80205474 => {
                cyc += 3;
                n.w8((n.r[10] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80205480u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80205480 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205498; return;
                } else {
                    cur_pc = 0x80205490;
                }
            }
            0x80205490 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802056D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80205498; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205498(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205498 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[13] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[13] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802054B8u64;
                n.r[6] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x802054B8 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x802054D0;
                } else {
                    cur_pc = 0x802054C8;
                }
            }
            0x802054C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802056D0; return;
                } else {
                    cur_pc = 0x802054D0;
                }
            }
            0x802054D0 => {
                cyc += 3;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x802054E8;
                } else {
                    cur_pc = 0x802054DC;
                }
            }
            0x802054DC => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802054F0;
                } else {
                    cur_pc = 0x802054E8;
                }
            }
            0x802054E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802056D0; return;
                } else {
                    cur_pc = 0x802054F0;
                }
            }
            0x802054F0 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80205510;
                } else {
                    cur_pc = 0x80205508;
                }
            }
            0x80205508 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802056D0; return;
                } else {
                    cur_pc = 0x80205510;
                }
            }
            0x80205510 => {
                cyc += 10;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x2F)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x1E), n.r[12] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[13] as u8);
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x64)) as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020562C; return;
                } else {
                    cur_pc = 0x80205538;
                }
            }
            0x80205538 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF8020554Cu64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.cycles = cyc; n.pc = 0x8020622C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020554c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020554C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80205564;
                } else {
                    cur_pc = 0x8020555C;
                }
            }
            0x8020555C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802056D0; return;
                } else {
                    cur_pc = 0x80205564;
                }
            }
            0x80205564 => {
                cyc += 16;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x1E)) as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r16(n.r[10] as u32) as u64;
                n.w16(n.r[25] as u32, n.r[1] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[24] as u32);
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205604; return;
                } else {
                    cur_pc = 0x802055A4;
                }
            }
            0x802055A4 => {
                cyc += 14;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x25)) as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[12] as u32);
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r16(n.r[24] as u32) as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w16(n.r[25] as u32, n.r[1] as u16);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x24)) as u64;
                let b_taken = n.r[9] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802055EC; return;
                } else {
                    cur_pc = 0x802055DC;
                }
            }
            0x802055DC => {
                cyc += 4;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x25)) as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1F), n.r[9] as u8);
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x1E), n.r[10] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205604; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802055EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802055ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802055EC => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[14] = n.r32((n.r[13] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802055A4; return;
                } else {
                    cur_pc = 0x80205604;
                }
            }
            0x80205604 => {
                cyc += 4;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x8020562C;
                } else {
                    cur_pc = 0x80205614;
                }
            }
            0x80205614 => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                n.r[11] = n.r8((n.r[24] as u32).wrapping_add(0x64)) as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205538; return;
                } else {
                    cur_pc = 0x8020562C;
                }
            }
            0x8020562C => {
                cyc += 4;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x24)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x80205644;
                } else {
                    cur_pc = 0x8020563C;
                }
            }
            0x8020563C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802056D0; return;
                } else {
                    cur_pc = 0x80205644;
                }
            }
            0x80205644 => {
                cyc += 12;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x8), n.r[15] as u16);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                n.cycles = cyc; n.pc = 0x80205670; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205670(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205670 => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x38)) as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0xE), n.r[11] as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205670; return; }
                    cur_pc = 0x80205670;
                } else {
                    cur_pc = 0x8020569C;
                }
            }
            0x8020569C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                cur_pc = 0x802056A0;
            }
            0x802056A0 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x158)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x34)) as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w8((n.r[24] as u32).wrapping_add(0xA), n.r[14] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802056A0; return; }
                    cur_pc = 0x802056A0;
                } else {
                    cur_pc = 0x802056CC;
                }
            }
            0x802056CC => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x802056D0;
            }
            0x802056D0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802056E0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFFFu64;
                n.w8((n.r[29] as u32).wrapping_add(0xF), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x8), 0u32);
                cur_pc = 0x802056F0;
            }
            0x802056F0 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xF)) as u64;
                n.r[15] = n.r[14] & 0x10u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020570C; return;
                } else {
                    cur_pc = 0x80205700;
                }
            }
            0x80205700 => {
                cyc += 3;
                n.r[24] = 0x15u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0xE), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205710; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8020570C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020570c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020570C => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0xE), 0u64 as u8);
                cur_pc = 0x80205710;
            }
            0x80205710 => {
                cyc += 5;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xF)) as u64;
                n.r[9] = n.r[4] & 0x400u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0xF), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x8020572C;
                } else {
                    cur_pc = 0x80205724;
                }
            }
            0x80205724 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80205730;
                } else {
                    cur_pc = 0x8020572C;
                }
            }
            0x8020572C => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x80205730;
            }
            0x80205730 => {
                cyc += 17;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xF)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xE)) as u64;
                n.r[11] = n.r[5] & 0xFFu64;
                n.r[13] = ((n.r[4] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = n.r[10] | n.r[11];
                n.r[4] = n.r[13];
                n.r[24] = n.r[12] & 0xFFu64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (16i64) { 1 } else { 0 };
                n.w8((n.r[29] as u32).wrapping_add(0xF), n.r[12] as u8);
                n.r[14] = n.r[4] & 0xFFFFu64;
                n.r[25] = n.r[24] ^ n.r[15];
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[9] as u32);
                n.r[4] = n.r[14];
                let b_taken = n.r[1] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0xF), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802056F0; return;
                } else {
                    cur_pc = 0x80205774;
                }
            }
            0x80205774 => {
                cyc += 7;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0xF)) as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[10] = n.r[2] & 0x1Fu64;
                n.r[2] = n.r[10];
                n.r[11] = n.r[2] & 0xFFu64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[11];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80205790 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xF), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x8), 0u32);
                n.cycles = cyc; n.pc = 0x8020579C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020579c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020579C => {
                cyc += 3;
                n.r[14] = 0x7u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                cur_pc = 0x802057A4;
            }
            0x802057A4 => {
                cyc += 4;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0xF)) as u64;
                n.r[24] = n.r[15] & 0x80u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x802057C0;
                } else {
                    cur_pc = 0x802057B4;
                }
            }
            0x802057B4 => {
                cyc += 3;
                n.r[25] = 0x85u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0xE), n.r[25] as u8);
                if b_taken {
                    cur_pc = 0x802057C4;
                } else {
                    cur_pc = 0x802057C0;
                }
            }
            0x802057C0 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0xE), 0u64 as u8);
                cur_pc = 0x802057C4;
            }
            0x802057C4 => {
                cyc += 6;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xF)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0x20u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[1];
                n.w8((n.r[29] as u32).wrapping_add(0xF), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x802057E8;
                } else {
                    cur_pc = 0x802057DC;
                }
            }
            0x802057DC => {
                cyc += 3;
                n.r[11] = n.r[9] & 0xFFu64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0xF), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020581C; return;
                } else {
                    cur_pc = 0x802057E8;
                }
            }
            0x802057E8 => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[4] as u32) as u64;
                n.r[14] = 0x1u64;
                n.r[15] = ((n.r[14] as u32) << (n.r[13] as u32 & 31)) as i32 as i64 as u64;
                n.r[24] = n.r[12] & n.r[15];
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x8020580C;
                } else {
                    cur_pc = 0x80205804;
                }
            }
            0x80205804 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80205810;
                } else {
                    cur_pc = 0x8020580C;
                }
            }
            0x8020580C => {
                cyc += 2;
                n.r[5] = 0u64;
                cur_pc = 0x80205810;
            }
            0x80205810 => {
                cyc += 4;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0xF)) as u64;
                n.r[8] = n.r[25] | n.r[5];
                n.w8((n.r[29] as u32).wrapping_add(0xF), n.r[8] as u8);
                n.cycles = cyc; n.pc = 0x8020581C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020581c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020581C => {
                cyc += 8;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0xF)) as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0xE)) as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[11] = n.r[10] ^ n.r[9];
                let b_taken = (n.r[13] as i64) >= 0;
                n.w8((n.r[29] as u32).wrapping_add(0xF), n.r[11] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802057A4; return;
                } else {
                    cur_pc = 0x8020583C;
                }
            }
            0x8020583C => {
                cyc += 6;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (33i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8020579C; return;
                } else {
                    cur_pc = 0x80205854;
                }
            }
            0x80205854 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0xF)) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80205860 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[4] as u32);
                let b_taken = (n.r[5] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0xC), 0u32);
                if b_taken {
                    cur_pc = 0x802058B0;
                } else {
                    cur_pc = 0x80205874;
                }
            }
            0x80205874 => {
                cyc += 15;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[15] as u32) as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.r[10] = n.r[9] & 0xFFFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[8] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205874; return; }
                    cur_pc = 0x80205874;
                } else {
                    cur_pc = 0x802058B0;
                }
            }
            0x802058B0 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[29] as u32).wrapping_add(0xA)) as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802058bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802058BC => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6), 0u64 as u16);
                n.w16(n.r[6] as u32, 0u64 as u16);
                n.r[14] = n.r16(n.r[6] as u32) as u64;
                n.w16(n.r[5] as u32, n.r[14] as u16);
                n.w32(n.r[29] as u32, 0u32);
                cur_pc = 0x802058D4;
            }
            0x802058D4 => {
                cyc += 17;
                n.r[15] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[24] as u32) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x6), n.r[25] as u16);
                n.r[8] = n.r16(n.r[5] as u32) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16(n.r[5] as u32, n.r[9] as u16);
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x6)) as u64;
                n.r[10] = n.r16(n.r[6] as u32) as u64;
                n.r[12] = !(n.r[11] | 0u64);
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w16(n.r[6] as u32, n.r[13] as u16);
                n.r[14] = n.r32(n.r[29] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x1Cu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32(n.r[29] as u32, n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802058D4; return; }
                    cur_pc = 0x802058D4;
                } else {
                    cur_pc = 0x80205918;
                }
            }
            0x80205918 => {
                cyc += 3;
                n.r[2] = 0u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80205924 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x33), 0u64 as u8);
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205974; return;
                } else {
                    cur_pc = 0x80205950;
                }
            }
            0x80205950 => {
                cyc += 3;
                n.w8((n.r[14] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF8020595Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8020595c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8020595C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80205974;
                } else {
                    cur_pc = 0x8020596C;
                }
            }
            0x8020596C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D2C; return;
                } else {
                    cur_pc = 0x80205974;
                }
            }
            0x80205974 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[31] = 0xFFFFFFFF80205984u64;
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802D9820; return;
            }
            0x80205984 => {
                cyc += 16;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[2] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x8), n.r[12] as u32);
                n.w32((n.r[11] as u32).wrapping_add(0xC), n.r[13] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[15] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.w32((n.r[24] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                cur_pc = 0x802059C0;
            }
            0x802059C0 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w8((n.r[8] as u32).wrapping_add(0x65), n.r[25] as u8);
                n.r[31] = 0xFFFFFFFF802059D4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x802059D4 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x802059EC;
                } else {
                    cur_pc = 0x802059E4;
                }
            }
            0x802059E4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D2C; return;
                } else {
                    cur_pc = 0x802059EC;
                }
            }
            0x802059EC => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205A04u64;
                n.r[5] = n.r32((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205a04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205A04 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80205A1C;
                } else {
                    cur_pc = 0x80205A14;
                }
            }
            0x80205A14 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D2C; return;
                } else {
                    cur_pc = 0x80205A1C;
                }
            }
            0x80205A1C => {
                cyc += 7;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = 0x1u64;
                n.r[11] = n.r[13] | 0x80u64;
                n.w8(n.r[14] as u32, n.r[11] as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                cur_pc = 0x80205A34;
            }
            0x80205A34 => {
                cyc += 11;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.r[10] = !(n.r[9] | 0u64);
                n.w8(n.r[8] as u32, n.r[10] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205A34; return; }
                    cur_pc = 0x80205A34;
                } else {
                    cur_pc = 0x80205A60;
                }
            }
            0x80205A60 => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205A7Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x80205A7C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80205A94;
                } else {
                    cur_pc = 0x80205A8C;
                }
            }
            0x80205A8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D2C; return;
                } else {
                    cur_pc = 0x80205A94;
                }
            }
            0x80205A94 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205AACu64;
                n.r[5] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205aac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205AAC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80205AC4;
                } else {
                    cur_pc = 0x80205ABC;
                }
            }
            0x80205ABC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D2C; return;
                } else {
                    cur_pc = 0x80205AC4;
                }
            }
            0x80205AC4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                cur_pc = 0x80205AC8;
            }
            0x80205AC8 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x34)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x54)) as u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    cur_pc = 0x80205AF8;
                } else {
                    cur_pc = 0x80205AE4;
                }
            }
            0x80205AE4 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205AC8; return; }
                    cur_pc = 0x80205AC8;
                } else {
                    cur_pc = 0x80205AF8;
                }
            }
            0x80205AF8 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0x20u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205B9C; return;
                } else {
                    cur_pc = 0x80205B08;
                }
            }
            0x80205B08 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205B80; return;
                } else {
                    cur_pc = 0x80205B14;
                }
            }
            0x80205B14 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80205B24u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80205B24 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205B3C; return;
                } else {
                    cur_pc = 0x80205B34;
                }
            }
            0x80205B34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80205B3C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205b3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205B3C => {
                cyc += 6;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205B54u64;
                n.r[5] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80205B54 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80205B6C;
                } else {
                    cur_pc = 0x80205B64;
                }
            }
            0x80205B64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D2C; return;
                } else {
                    cur_pc = 0x80205B6C;
                }
            }
            0x80205B6C => {
                cyc += 5;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.r[1] = 0x80u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x80205B9C;
                } else {
                    cur_pc = 0x80205B80;
                }
            }
            0x80205B80 => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (62i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802059C0; return;
                } else {
                    cur_pc = 0x80205B9C;
                }
            }
            0x80205B9C => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80205BACu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80205BAC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80205BC4;
                } else {
                    cur_pc = 0x80205BBC;
                }
            }
            0x80205BBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D2C; return;
                } else {
                    cur_pc = 0x80205BC4;
                }
            }
            0x80205BC4 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205BDC; return;
                } else {
                    cur_pc = 0x80205BD0;
                }
            }
            0x80205BD0 => {
                cyc += 3;
                n.r[24] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[24] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205BE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80205BDC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205bdc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205BDC => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x33), 0u64 as u8);
                cur_pc = 0x80205BE0;
            }
            0x80205BE0 => {
                cyc += 19;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x18)) as u64;
                n.r[10] = n.r[9] & 0xFFFEu64;
                n.r[12] = n.r[10] | n.r[8];
                n.w16((n.r[13] as u32).wrapping_add(0x18), n.r[12] as u16);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x1A), n.r[11] as u8);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x1B)) as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x1B), n.r[24] as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[4] = n.r[9];
                n.r[5] = ((n.r[9] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205C2Cu64;
                n.r[6] = ((n.r[9] as u32).wrapping_add(0x1E)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802058BC; return;
            }
            0x80205C2C => {
                cyc += 14;
                n.r[10] = 0x1u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[10] as u16);
                n.r[12] = 0x3u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w16((n.r[13] as u32).wrapping_add(0x2), n.r[12] as u16);
                n.r[11] = 0x4u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x4), n.r[11] as u16);
                n.r[15] = 0x6u64;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w16((n.r[24] as u32).wrapping_add(0x6), n.r[15] as u16);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.cycles = cyc; n.pc = 0x80205C60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205c60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205C60 => {
                cyc += 11;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.r[10] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[6] as u32).wrapping_add(0x20)) as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF80205C8Cu64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x80205C8C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x80205CA4;
                } else {
                    cur_pc = 0x80205C9C;
                }
            }
            0x80205C9C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D2C; return;
                } else {
                    cur_pc = 0x80205CA4;
                }
            }
            0x80205CA4 => {
                cyc += 5;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205C60; return; }
                    cur_pc = 0x80205C60;
                } else {
                    cur_pc = 0x80205CB8;
                }
            }
            0x80205CB8 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205CD0u64;
                n.r[5] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80205CD0 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80205CE8;
                } else {
                    cur_pc = 0x80205CE0;
                }
            }
            0x80205CE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D2C; return;
                } else {
                    cur_pc = 0x80205CE8;
                }
            }
            0x80205CE8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                cur_pc = 0x80205CEC;
            }
            0x80205CEC => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x54)) as u64;
                let b_taken = n.r[10] == n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D14; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80205D0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205d0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205D0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xAu64;
                if b_taken {
                    cur_pc = 0x80205D2C;
                } else {
                    cur_pc = 0x80205D14;
                }
            }
            0x80205D14 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (32i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205CEC; return;
                } else {
                    cur_pc = 0x80205D28;
                }
            }
            0x80205D28 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x80205D2C;
            }
            0x80205D2C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80205D3C => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D84; return;
                } else {
                    cur_pc = 0x80205D60;
                }
            }
            0x80205D60 => {
                cyc += 3;
                n.w8((n.r[14] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80205D6Cu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80205D6C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205D84; return;
                } else {
                    cur_pc = 0x80205D7C;
                }
            }
            0x80205D7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205EC4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80205D84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205d84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205D84 => {
                cyc += 15;
                n.r[25] = 0x1u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16(n.r[8] as u32, n.r[25] as u16);
                n.r[9] = 0x3u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16((n.r[10] as u32).wrapping_add(0x2), n.r[9] as u16);
                n.r[11] = 0x4u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u16);
                n.r[13] = 0x6u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w16((n.r[15] as u32).wrapping_add(0x6), n.r[13] as u16);
                n.r[14] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                cur_pc = 0x80205DBC;
            }
            0x80205DBC => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[6] as u32).wrapping_add(0x30)) as u64;
                n.r[4] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205DE0u64;
                n.r[5] = n.r32((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80205DE0 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x80205DF8;
                } else {
                    cur_pc = 0x80205DF0;
                }
            }
            0x80205DF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205EC4; return;
                } else {
                    cur_pc = 0x80205DF8;
                }
            }
            0x80205DF8 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x2A)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205E08u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802058BC; return;
            }
            0x80205E08 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as u64;
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0x1C)) as u64;
                let b_taken = n.r[11] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205E2C; return;
                } else {
                    cur_pc = 0x80205E1C;
                }
            }
            0x80205E1C => {
                cyc += 4;
                n.r[13] = n.r16((n.r[10] as u32).wrapping_add(0x1E)) as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x28)) as u64;
                let b_taken = n.r[13] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205E40; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80205E2C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205e2c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205E2C => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205DBC; return;
                } else {
                    cur_pc = 0x80205E40;
                }
            }
            0x80205E40 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x80205E58;
                } else {
                    cur_pc = 0x80205E50;
                }
            }
            0x80205E50 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xAu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205EC4; return;
                } else {
                    cur_pc = 0x80205E58;
                }
            }
            0x80205E58 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                cur_pc = 0x80205E5C;
            }
            0x80205E5C => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    cur_pc = 0x80205EAC;
                } else {
                    cur_pc = 0x80205E6C;
                }
            }
            0x80205E6C => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r16((n.r[6] as u32).wrapping_add(0x30)) as u64;
                n.r[10] = 0x1u64;
                n.r[4] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF80205E94u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80206970; return;
            }
            0x80205E94 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x80205EAC;
                } else {
                    cur_pc = 0x80205EA4;
                }
            }
            0x80205EA4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205EC4; return;
                } else {
                    cur_pc = 0x80205EAC;
                }
            }
            0x80205EAC => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80205E5C; return; }
                    cur_pc = 0x80205E5C;
                } else {
                    cur_pc = 0x80205EC0;
                }
            }
            0x80205EC0 => {
                cyc += 2;
                n.r[2] = 0u64;
                n.cycles = cyc; n.pc = 0x80205EC4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205ec4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205EC4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80205ED4 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r8((n.r[14] as u32).wrapping_add(0x65)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x80205F14;
                } else {
                    cur_pc = 0x80205EF0;
                }
            }
            0x80205EF0 => {
                cyc += 3;
                n.w8((n.r[14] as u32).wrapping_add(0x65), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80205EFCu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8020654C; return;
            }
            0x80205EFC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x80205F14;
                } else {
                    cur_pc = 0x80205F0C;
                }
            }
            0x80205F0C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206120; return;
                } else {
                    cur_pc = 0x80205F14;
                }
            }
            0x80205F14 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205F2Cu64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802065C0; return;
            }
            0x80205F2C => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80205F44;
                } else {
                    cur_pc = 0x80205F3C;
                }
            }
            0x80205F3C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206120; return;
                } else {
                    cur_pc = 0x80205F44;
                }
            }
            0x80205F44 => {
                cyc += 4;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x62)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205F54u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802058BC; return;
            }
            0x80205F54 => {
                cyc += 6;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.r[10] = n.r16((n.r[9] as u32).wrapping_add(0x1C)) as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x62)) as u64;
                let b_taken = n.r[10] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80205F7C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80205F6C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205f6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205F6C => {
                cyc += 4;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x1E)) as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x60)) as u64;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    cur_pc = 0x80205FE4;
                } else {
                    cur_pc = 0x80205F7C;
                }
            }
            0x80205F7C => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205F88u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205D3C; return;
            }
            0x80205F88 => {
                cyc += 5;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x80205FD0;
                } else {
                    cur_pc = 0x80205F9C;
                }
            }
            0x80205F9C => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80205FACu64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205924; return;
            }
            0x80205FAC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x80205FC4;
                } else {
                    cur_pc = 0x80205FBC;
                }
            }
            0x80205FBC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206120; return;
                } else {
                    cur_pc = 0x80205FC4;
                }
            }
            0x80205FC4 => {
                cyc += 3;
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                if b_taken {
                    cur_pc = 0x80205FE4;
                } else {
                    cur_pc = 0x80205FD0;
                }
            }
            0x80205FD0 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x80205FE4;
                } else {
                    cur_pc = 0x80205FDC;
                }
            }
            0x80205FDC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[25];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206120; return;
                } else {
                    cur_pc = 0x80205FE4;
                }
            }
            0x80205FE4 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[11] = n.r[10] & 0x1u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80206040; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80205FF8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80205ff8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80205FF8 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[31] = 0xFFFFFFFF80206008u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80205924; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

