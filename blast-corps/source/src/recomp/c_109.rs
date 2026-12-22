// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802C1000 {
            if v_pc < 0x802C0868 {
                if v_pc < 0x802C03F0 {
                    if v_pc < 0x802C01A0 {
                        if v_pc >= 0x802C0000 && v_pc <= 0x802C0084 { f_802c0000(n); }
                        else                         if v_pc >= 0x802C0094 && v_pc <= 0x802C00F4 { f_802c0094(n); }
                        else                         if v_pc >= 0x802C0108 && v_pc <= 0x802C0198 { f_802c0108(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C01A0 && v_pc <= 0x802C0224 { f_802c01a0(n); }
                        else                         if v_pc >= 0x802C0244 && v_pc <= 0x802C02D8 { f_802c0244(n); }
                        else                         if v_pc >= 0x802C02E0 && v_pc <= 0x802C0350 { f_802c02e0(n); }
                        else                         if v_pc >= 0x802C0358 && v_pc <= 0x802C03E8 { f_802c0358(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C05D8 {
                        if v_pc >= 0x802C03F0 && v_pc <= 0x802C046C { f_802c03f0(n); }
                        else                         if v_pc >= 0x802C049C && v_pc <= 0x802C0534 { f_802c049c(n); }
                        else                         if v_pc >= 0x802C0538 && v_pc <= 0x802C05CC { f_802c0538(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C05D8 && v_pc <= 0x802C0674 { f_802c05d8(n); }
                        else                         if v_pc >= 0x802C0684 && v_pc <= 0x802C0730 { f_802c0684(n); }
                        else                         if v_pc >= 0x802C0738 && v_pc <= 0x802C07D8 { f_802c0738(n); }
                        else                         if v_pc >= 0x802C07E4 && v_pc <= 0x802C0864 { f_802c07e4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802C0C84 {
                    if v_pc < 0x802C0A5C {
                        if v_pc >= 0x802C0868 && v_pc <= 0x802C0904 { f_802c0868(n); }
                        else                         if v_pc >= 0x802C0910 && v_pc <= 0x802C0988 { f_802c0910(n); }
                        else                         if v_pc >= 0x802C09B8 && v_pc <= 0x802C0A54 { f_802c09b8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C0A5C && v_pc <= 0x802C0AFC { f_802c0a5c(n); }
                        else                         if v_pc >= 0x802C0B04 && v_pc <= 0x802C0B6C { f_802c0b04(n); }
                        else                         if v_pc >= 0x802C0B74 && v_pc <= 0x802C0BC8 { f_802c0b74(n); }
                        else                         if v_pc >= 0x802C0BE0 && v_pc <= 0x802C0C64 { f_802c0be0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C0E40 {
                        if v_pc >= 0x802C0C84 && v_pc <= 0x802C0D10 { f_802c0c84(n); }
                        else                         if v_pc >= 0x802C0D20 && v_pc <= 0x802C0DBC { f_802c0d20(n); }
                        else                         if v_pc >= 0x802C0DC0 && v_pc <= 0x802C0DFC { f_802c0dc0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C0E40 && v_pc <= 0x802C0E40 { f_802c0e40(n); }
                        else                         if v_pc >= 0x802C0E8C && v_pc <= 0x802C0F1C { f_802c0e8c(n); }
                        else                         if v_pc >= 0x802C0F28 && v_pc <= 0x802C0F7C { f_802c0f28(n); }
                        else                         if v_pc >= 0x802C0F84 && v_pc <= 0x802C0FE8 { f_802c0f84(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802C1780 {
                if v_pc < 0x802C138C {
                    if v_pc < 0x802C11B0 {
                        if v_pc >= 0x802C1000 && v_pc <= 0x802C1094 { f_802c1000(n); }
                        else                         if v_pc >= 0x802C109C && v_pc <= 0x802C1114 { f_802c109c(n); }
                        else                         if v_pc >= 0x802C1128 && v_pc <= 0x802C1190 { f_802c1128(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C11B0 && v_pc <= 0x802C11B0 { f_802c11b0(n); }
                        else                         if v_pc >= 0x802C1214 && v_pc <= 0x802C1214 { f_802c1214(n); }
                        else                         if v_pc >= 0x802C1294 && v_pc <= 0x802C1328 { f_802c1294(n); }
                        else                         if v_pc >= 0x802C1334 && v_pc <= 0x802C1370 { f_802c1334(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C157C {
                        if v_pc >= 0x802C138C && v_pc <= 0x802C1424 { f_802c138c(n); }
                        else                         if v_pc >= 0x802C1438 && v_pc <= 0x802C14D0 { f_802c1438(n); }
                        else                         if v_pc >= 0x802C14D8 && v_pc <= 0x802C1568 { f_802c14d8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C157C && v_pc <= 0x802C15E8 { f_802c157c(n); }
                        else                         if v_pc >= 0x802C15F8 && v_pc <= 0x802C1658 { f_802c15f8(n); }
                        else                         if v_pc >= 0x802C1660 && v_pc <= 0x802C1660 { f_802c1660(n); }
                        else                         if v_pc >= 0x802C16E0 && v_pc <= 0x802C1778 { f_802c16e0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802C1B9C {
                    if v_pc < 0x802C1964 {
                        if v_pc >= 0x802C1780 && v_pc <= 0x802C1804 { f_802c1780(n); }
                        else                         if v_pc >= 0x802C1834 && v_pc <= 0x802C1850 { f_802c1834(n); }
                        else                         if v_pc >= 0x802C18C8 && v_pc <= 0x802C195C { f_802c18c8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C1964 && v_pc <= 0x802C19D4 { f_802c1964(n); }
                        else                         if v_pc >= 0x802C19DC && v_pc <= 0x802C1A78 { f_802c19dc(n); }
                        else                         if v_pc >= 0x802C1A84 && v_pc <= 0x802C1AFC { f_802c1a84(n); }
                        else                         if v_pc >= 0x802C1B1C && v_pc <= 0x802C1B7C { f_802c1b1c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802C1DD0 {
                        if v_pc >= 0x802C1B9C && v_pc <= 0x802C1C40 { f_802c1b9c(n); }
                        else                         if v_pc >= 0x802C1C48 && v_pc <= 0x802C1CD8 { f_802c1c48(n); }
                        else                         if v_pc >= 0x802C1CEC && v_pc <= 0x802C1D58 { f_802c1cec(n); }
                        else                         if v_pc >= 0x802C1D60 && v_pc <= 0x802C1D98 { f_802c1d60(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802C1DD0 && v_pc <= 0x802C1E58 { f_802c1dd0(n); }
                        else                         if v_pc >= 0x802C1E5C && v_pc <= 0x802C1E94 { f_802c1e5c(n); }
                        else                         if v_pc >= 0x802C1EE0 && v_pc <= 0x802C1F60 { f_802c1ee0(n); }
                        else                         if v_pc >= 0x802C1F70 && v_pc <= 0x802C1FFC { f_802c1f70(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802C0000 || nxt > 0x802C1FFC { return; }
    }
}

pub fn f_802c0000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0000 => {
                cyc += 3;
                n.r[15] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D1), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C024C; return;
                } else {
                    cur_pc = 0x802C000C;
                }
            }
            0x802C000C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C0014u64;
                n.cycles = cyc; n.pc = 0x802C0284; return;
            }
            0x802C0014 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C024C; return;
                } else {
                    cur_pc = 0x802C001C;
                }
            }
            0x802C001C => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF803F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x7800)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[10] as u32) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802C0048;
                } else {
                    cur_pc = 0x802C0030;
                }
            }
            0x802C0030 => {
                cyc += 6;
                n.r[15] = 0x64u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x34D6), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x34D4), n.r[15] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C024C; return;
                } else {
                    cur_pc = 0x802C0048;
                }
            }
            0x802C0048 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x5E50)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                cur_pc = 0x802C005C;
            }
            0x802C005C => {
                cyc += 3;
                n.r[11] = n.r8(n.r[10] as u32) as u64;
                let b_taken = n.r[11] != n.r[24];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0170; return;
                } else {
                    cur_pc = 0x802C0068;
                }
            }
            0x802C0068 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x1)) as u64;
                let b_taken = n.r[11] != n.r[30];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0170; return;
                } else {
                    cur_pc = 0x802C0074;
                }
            }
            0x802C0074 => {
                cyc += 4;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0xFCu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C009C; return;
                } else {
                    cur_pc = 0x802C0084;
                }
            }
            0x802C0084 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x7804)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C0094; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0094(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0094 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01C0; return;
                } else {
                    cur_pc = 0x802C009C;
                }
            }
            0x802C009C => {
                cyc += 3;
                n.r[1] = 0xFBu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802C00C0;
                } else {
                    cur_pc = 0x802C00A8;
                }
            }
            0x802C00A8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C00B0u64;
                n.cycles = cyc; n.pc = 0x802C038C; return;
            }
            0x802C00B0 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0170; return;
                } else {
                    cur_pc = 0x802C00B8;
                }
            }
            0x802C00B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01D4; return;
                } else {
                    cur_pc = 0x802C00C0;
                }
            }
            0x802C00C0 => {
                cyc += 3;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x802C00E8;
                } else {
                    cur_pc = 0x802C00CC;
                }
            }
            0x802C00CC => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x77FC)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[11] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0170; return;
                } else {
                    cur_pc = 0x802C00E0;
                }
            }
            0x802C00E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01E8; return;
                } else {
                    cur_pc = 0x802C00E8;
                }
            }
            0x802C00E8 => {
                cyc += 3;
                n.r[1] = 0xFEu64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0110; return;
                } else {
                    cur_pc = 0x802C00F4;
                }
            }
            0x802C00F4 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x77FC)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[11] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0170; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C0108; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0108(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0108 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01E8; return;
                } else {
                    cur_pc = 0x802C0110;
                }
            }
            0x802C0110 => {
                cyc += 3;
                n.r[1] = 0xFDu64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01E8; return;
                } else {
                    cur_pc = 0x802C011C;
                }
            }
            0x802C011C => {
                cyc += 3;
                n.r[2] = n.r[11];
                n.r[31] = 0xFFFFFFFF802C0128u64;
                n.r[3] = n.r[12];
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802C0128 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01A0; return;
                } else {
                    cur_pc = 0x802C0130;
                }
            }
            0x802C0130 => {
                cyc += 16;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x4)) as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x5)) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[10] as u32);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[10] = n.fpu_mfc1(0);
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.multu(n.r[10] as u32, n.r[15] as u32);
                n.r[15] = n.lo;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0224; return;
                } else {
                    cur_pc = 0x802C0170;
                }
            }
            0x802C0170 => {
                cyc += 4;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0xFCu64;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFBu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01B8; return;
                } else {
                    cur_pc = 0x802C0180;
                }
            }
            0x802C0180 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFDu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01B8; return;
                } else {
                    cur_pc = 0x802C0188;
                }
            }
            0x802C0188 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01B0; return;
                } else {
                    cur_pc = 0x802C0190;
                }
            }
            0x802C0190 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0xFEu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01B0; return;
                } else {
                    cur_pc = 0x802C0198;
                }
            }
            0x802C0198 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C01B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C01A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c01a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C01A0 => {
                cyc += 4;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x3)) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C005C; return;
                } else {
                    cur_pc = 0x802C01B0;
                }
            }
            0x802C01B0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C005C; return;
                } else {
                    cur_pc = 0x802C01B8;
                }
            }
            0x802C01B8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C005C; return;
                } else {
                    cur_pc = 0x802C01C0;
                }
            }
            0x802C01C0 => {
                cyc += 5;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x3)) as u64;
                n.multu(n.r[11] as u32, n.r[15] as u32);
                n.r[15] = n.lo;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C0224;
                } else {
                    cur_pc = 0x802C01D4;
                }
            }
            0x802C01D4 => {
                cyc += 5;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x3)) as u64;
                n.multu(n.r[11] as u32, n.r[15] as u32);
                n.r[15] = n.lo;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C0224;
                } else {
                    cur_pc = 0x802C01E8;
                }
            }
            0x802C01E8 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x77FC)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                let b_taken = (n.r[11] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802C0200;
                } else {
                    cur_pc = 0x802C01FC;
                }
            }
            0x802C01FC => {
                cyc += 2;
                n.r[11] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C0200;
            }
            0x802C0200 => {
                cyc += 10;
                n.multu(n.r[11] as u32, n.r[15] as u32);
                n.r[15] = n.r8((n.r[10] as u32).wrapping_add(0x3)) as u64;
                n.r[11] = n.lo;
                n.multu(n.r[11] as u32, n.r[15] as u32);
                n.r[15] = n.lo;
                n.r[15] = ((n.r[15] as u32) >> 4) as i32 as i64 as u64;
                cur_pc = 0x802C0224;
            }
            0x802C0224 => {
                cyc += 8;
                n.divu(n.r[15] as u32, n.r[28] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x34D6), n.r[15] as u16);
                n.r[15] = n.lo;
                n.r[15] = n.lo;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = n.r[28] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0248; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C0244; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0244(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0244 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C0244); return;
            }
            0x802C0248 => {
                cyc += 2;
                n.w16((n.r[1] as u32).wrapping_sub(0x34D4), n.r[15] as u16);
                cur_pc = 0x802C024C;
            }
            0x802C024C => {
                cyc += 14;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C0284 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x780C)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                let b_taken = n.r[2] == 0u64;
                n.r[10] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802C02BC;
                } else {
                    cur_pc = 0x802C02A8;
                }
            }
            0x802C02A8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0x1u64;
                n.r[15] = 0x64u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780C), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0374; return;
                } else {
                    cur_pc = 0x802C02BC;
                }
            }
            0x802C02BC => {
                cyc += 7;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x740C)) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7F98)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0320; return;
                } else {
                    cur_pc = 0x802C02D8;
                }
            }
            0x802C02D8 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF80300000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x5E10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C02E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c02e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C02E0 => {
                cyc += 3;
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802C0320;
                } else {
                    cur_pc = 0x802C02EC;
                }
            }
            0x802C02EC => {
                cyc += 5;
                n.r[4] = 0x1u64;
                n.r[4] = ((n.r[4] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.r[3] = n.r[3] & n.r[4];
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C02E0; return; }
                    cur_pc = 0x802C02E0;
                } else {
                    cur_pc = 0x802C0300;
                }
            }
            0x802C0300 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[3] != n.r[4];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C02E0; return; }
                    cur_pc = 0x802C02E0;
                } else {
                    cur_pc = 0x802C0318;
                }
            }
            0x802C0318 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                n.r[15] = 0x64u64;
                cur_pc = 0x802C0320;
            }
            0x802C0320 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802C033C;
                } else {
                    cur_pc = 0x802C032C;
                }
            }
            0x802C032C => {
                cyc += 2;
                let b_taken = n.r[28] != n.r[1];
                if b_taken {
                    cur_pc = 0x802C033C;
                } else {
                    cur_pc = 0x802C0334;
                }
            }
            0x802C0334 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                n.r[15] = 0x64u64;
                cur_pc = 0x802C033C;
            }
            0x802C033C => {
                cyc += 3;
                n.r[1] = 0xAu64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0358; return;
                } else {
                    cur_pc = 0x802C0348;
                }
            }
            0x802C0348 => {
                cyc += 2;
                let b_taken = n.r[28] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0358; return;
                } else {
                    cur_pc = 0x802C0350;
                }
            }
            0x802C0350 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                n.r[15] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802C0358; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0358(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0358 => {
                cyc += 3;
                n.r[1] = 0x10u64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802C0374;
                } else {
                    cur_pc = 0x802C0364;
                }
            }
            0x802C0364 => {
                cyc += 2;
                let b_taken = n.r[28] != n.r[1];
                if b_taken {
                    cur_pc = 0x802C0374;
                } else {
                    cur_pc = 0x802C036C;
                }
            }
            0x802C036C => {
                cyc += 3;
                n.r[10] = 0x1u64;
                n.r[15] = 0x64u64;
                cur_pc = 0x802C0374;
            }
            0x802C0374 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C038C => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[12]);
                n.r[3] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[6] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                n.r[4] = n.r32((n.r[3] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[3] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C03D4;
            }
            0x802C03D4 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0438; return;
                } else {
                    cur_pc = 0x802C03DC;
                }
            }
            0x802C03DC => {
                cyc += 4;
                n.r[7] = n.r8((n.r[4] as u32).wrapping_add(0x2)) as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[8] = n.r[7];
                cur_pc = 0x802C03E8;
            }
            0x802C03E8 => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0428; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C03F0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c03f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C03F0 => {
                cyc += 4;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[10] == n.r[2];
                if b_taken {
                    cur_pc = 0x802C0408;
                } else {
                    cur_pc = 0x802C0400;
                }
            }
            0x802C0400 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C03E8; return;
                } else {
                    cur_pc = 0x802C0408;
                }
            }
            0x802C0408 => {
                cyc += 6;
                n.r[12] = n.r8(n.r[4] as u32) as u64;
                n.r[1] = 0x64u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1)) as u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C0428;
                } else {
                    cur_pc = 0x802C0420;
                }
            }
            0x802C0420 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802C046C;
                } else {
                    cur_pc = 0x802C0428;
                }
            }
            0x802C0428 => {
                cyc += 4;
                n.r[8] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C03D4; return;
                } else {
                    cur_pc = 0x802C0438;
                }
            }
            0x802C0438 => {
                cyc += 12;
                n.r[4] = n.r32((n.r[3] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_sub(0x2)) as i16 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x73F4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x578)) as i32 as i64 as u64;
                n.r[1] = if (n.r[5] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802C046C;
                } else {
                    cur_pc = 0x802C0468;
                }
            }
            0x802C0468 => {
                cyc += 2;
                n.r[11] = 0x0u64;
                cur_pc = 0x802C046C;
            }
            0x802C046C => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c049c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C049C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x3968)) as i32 as i64 as u64;
                n.r[3] = 0x1Eu64;
                n.r[4] = 0x1u64;
                cur_pc = 0x802C04C0;
            }
            0x802C04C0 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802C04D8;
                } else {
                    cur_pc = 0x802C04C8;
                }
            }
            0x802C04C8 => {
                cyc += 4;
                n.w8((n.r[2] as u32).wrapping_add(0x34), n.r[4] as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C04C0; return; }
                    cur_pc = 0x802C04C0;
                } else {
                    cur_pc = 0x802C04D8;
                }
            }
            0x802C04D8 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C04F0 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x3968)) as i32 as i64 as u64;
                n.r[5] = 0x1Eu64;
                cur_pc = 0x802C0514;
            }
            0x802C0514 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0558; return;
                } else {
                    cur_pc = 0x802C051C;
                }
            }
            0x802C051C => {
                cyc += 3;
                n.r[6] = n.r8((n.r[4] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    cur_pc = 0x802C0534;
                } else {
                    cur_pc = 0x802C0528;
                }
            }
            0x802C0528 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C0514; return; }
                    cur_pc = 0x802C0514;
                } else {
                    cur_pc = 0x802C0534;
                }
            }
            0x802C0534 => {
                cyc += 2;
                n.r[5] = 0x38u64;
                n.cycles = cyc; n.pc = 0x802C0538; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0538(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0538 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802C0558;
                } else {
                    cur_pc = 0x802C0540;
                }
            }
            0x802C0540 => {
                cyc += 6;
                n.r[6] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[4] as u32).wrapping_sub(0x4), n.r[6] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C0538; return; }
                    cur_pc = 0x802C0538;
                } else {
                    cur_pc = 0x802C0558;
                }
            }
            0x802C0558 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C0574 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x3968)) as i32 as i64 as u64;
                n.r[3] = 0x1Eu64;
                cur_pc = 0x802C05A8;
            }
            0x802C05A8 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0898; return;
                } else {
                    cur_pc = 0x802C05B0;
                }
            }
            0x802C05B0 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x34)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0890; return;
                } else {
                    cur_pc = 0x802C05C0;
                }
            }
            0x802C05C0 => {
                cyc += 3;
                n.r[4] = n.r16((n.r[2] as u32).wrapping_add(0x2C)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C05D8; return;
                } else {
                    cur_pc = 0x802C05CC;
                }
            }
            0x802C05CC => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[2] as u32).wrapping_add(0x2C), n.r[4] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0890; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C05D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c05d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C05D8 => {
                cyc += 24;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x31)) as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x6270)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 2) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x49D8)) as i32 as i64 as u64;
                n.r[12] = n.r64(n.r[11] as u32);
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.r[5] = 0xFFFFFFFF802C0000u64;
                n.r[12] = ((n.r[12] as u32) >> 4) as i32 as i64 as u64;
                n.divu(n.r[12] as u32, n.r[9] as u32);
                n.r[11] = n.hi;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[8] as u32).wrapping_add(0x1)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x3FFC)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.r[4] = ((n.r[4] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r8((n.r[2] as u32).wrapping_add(0x31)) as u64;
                n.r[1] = 0x15u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802C063C;
                } else {
                    cur_pc = 0x802C0638;
                }
            }
            0x802C0638 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C0638); return;
            }
            0x802C063C => {
                cyc += 14;
                n.r[8] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[2] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[2] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[2] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[2] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[2] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[2] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[2] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = n.r[5] == n.r[1];
                n.r[21] = n.r8((n.r[2] as u32).wrapping_add(0x35)) as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C06A8; return;
                } else {
                    cur_pc = 0x802C0674;
                }
            }
            0x802C0674 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7810)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C06A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C0684; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0684(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0684 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x232C)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802C06F0;
                } else {
                    cur_pc = 0x802C0694;
                }
            }
            0x802C0694 => {
                cyc += 5;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x2329)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[5] != n.r[1];
                if b_taken {
                    cur_pc = 0x802C06F0;
                } else {
                    cur_pc = 0x802C06A8;
                }
            }
            0x802C06A8 => {
                cyc += 16;
                n.r[7] = 0x1u64;
                n.r[8] = n.r[8];
                n.r[9] = n.r[9];
                n.r[10] = 0x0u64;
                n.r[11] = n.r[11];
                n.r[12] = n.r[12];
                n.r[13] = n.r[13];
                n.r[14] = n.r[14];
                n.r[15] = n.r[15];
                n.r[16] = n.r[16];
                n.r[17] = n.r[17];
                n.r[18] = n.r[18];
                n.r[19] = n.r[19];
                n.r[20] = n.r[20];
                n.r[31] = 0xFFFFFFFF802C06E8u64;
                n.r[21] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802C06E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C0730;
                } else {
                    cur_pc = 0x802C06F0;
                }
            }
            0x802C06F0 => {
                cyc += 16;
                n.r[7] = 0x0u64;
                n.r[8] = n.r[8];
                n.r[9] = n.r[9];
                n.r[10] = 0x0u64;
                n.r[11] = n.r[11];
                n.r[12] = n.r[12];
                n.r[13] = n.r[13];
                n.r[14] = n.r[14];
                n.r[15] = n.r[15];
                n.r[16] = n.r[16];
                n.r[17] = n.r[17];
                n.r[18] = n.r[18];
                n.r[19] = n.r[19];
                n.r[20] = n.r[20];
                n.r[31] = 0xFFFFFFFF802C0730u64;
                n.r[21] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802C0730 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0868; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C0738; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0738(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0738 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r64((n.r[5] as u32).wrapping_add(0x4A98));
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0868; return;
                } else {
                    cur_pc = 0x802C0748;
                }
            }
            0x802C0748 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x43D6)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0868; return;
                } else {
                    cur_pc = 0x802C0758;
                }
            }
            0x802C0758 => {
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
                cur_pc = 0x802C07D8;
            }
            0x802C07D8 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C07E4u64;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x31)) as u64;
                n.cycles = cyc; n.pc = 0x802619D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c07e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C07E4 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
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
                cur_pc = 0x802C0814;
            }
            0x802C0814 => {
                cyc += 21;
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
                cur_pc = 0x802C0864;
            }
            0x802C0864 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C0868; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0868(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0868 => {
                cyc += 7;
                n.r[5] = 0x1u64;
                n.w8((n.r[2] as u32).wrapping_add(0x34), n.r[5] as u8);
                n.r[5] = n.r16((n.r[2] as u32).wrapping_add(0x2E)) as u64;
                n.r[11] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[2] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[5] == 0u64;
                n.r[13] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C0890;
                } else {
                    cur_pc = 0x802C0884;
                }
            }
            0x802C0884 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[2] as u32).wrapping_add(0x30)) as u64;
                n.r[31] = 0xFFFFFFFF802C0890u64;
                n.r[14] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C18D4; return;
            }
            0x802C0890 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C05A8; return;
                } else {
                    cur_pc = 0x802C0898;
                }
            }
            0x802C0898 => {
                cyc += 11;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C08C4 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x900)) as i32 as i64 as u64;
                n.r[4] = 0x4u64;
                cur_pc = 0x802C08EC;
            }
            0x802C08EC => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0988; return;
                } else {
                    cur_pc = 0x802C08F4;
                }
            }
            0x802C08F4 => {
                cyc += 4;
                n.r[5] = n.r16((n.r[3] as u32).wrapping_add(0x4B0)) as i16 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0920; return;
                } else {
                    cur_pc = 0x802C0904;
                }
            }
            0x802C0904 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0x4B2)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0918; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C0910; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0910(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0910 => {
                cyc += 3;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[3] as u32).wrapping_add(0x4B2), n.r[5] as u8);
                cur_pc = 0x802C0918;
            }
            0x802C0918 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4B8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C08EC; return;
                } else {
                    cur_pc = 0x802C0920;
                }
            }
            0x802C0920 => {
                cyc += 3;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                let b_taken = (n.r[5] as i64) > 0;
                if b_taken {
                    cur_pc = 0x802C0940;
                } else {
                    cur_pc = 0x802C092C;
                }
            }
            0x802C092C => {
                cyc += 5;
                n.r[5] = 0x3u64;
                n.w16((n.r[3] as u32).wrapping_add(0x4B0), 0u64 as u16);
                n.w8((n.r[3] as u32).wrapping_add(0x4B2), n.r[5] as u8);
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4B8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C08EC; return;
                } else {
                    cur_pc = 0x802C0940;
                }
            }
            0x802C0940 => {
                cyc += 18;
                n.w16((n.r[3] as u32).wrapping_add(0x4B0), n.r[5] as u16);
                n.r[1] = 0xFFFFFFFFE7000000u64;
                n.w32(n.r[2] as u32, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFFB000000u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), 0u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[1] as u32);
                n.r[6] = 0xFFFFFFFF80000000u64;
                n.r[7] = ((n.r[3] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[2] as u32).wrapping_sub(0x4), n.r[5] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x6000000u64;
                n.w32(n.r[2] as u32, n.r[1] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[7] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4B8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C08EC; return;
                } else {
                    cur_pc = 0x802C0988;
                }
            }
            0x802C0988 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32(n.r[2] as u32, n.r[1] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c09b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C09B8 => {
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
                cur_pc = 0x802C0A38;
            }
            0x802C0A38 => {
                cyc += 4;
                n.r[2] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0BE0; return;
                } else {
                    cur_pc = 0x802C0A48;
                }
            }
            0x802C0A48 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x900)) as i32 as i64 as u64;
                n.r[4] = 0x4u64;
                cur_pc = 0x802C0A54;
            }
            0x802C0A54 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0BE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C0A5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0a5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0A5C => {
                cyc += 3;
                n.r[5] = n.r16((n.r[3] as u32).wrapping_add(0x4B0)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802C0A74;
                } else {
                    cur_pc = 0x802C0A68;
                }
            }
            0x802C0A68 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0x4B2)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802C0A80;
                } else {
                    cur_pc = 0x802C0A74;
                }
            }
            0x802C0A74 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x4B8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0A54; return;
                } else {
                    cur_pc = 0x802C0A80;
                }
            }
            0x802C0A80 => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFFFFEF0000u64;
                n.r[1] = n.r[1] | 0x9u64;
                n.r[4] = ((n.r[2] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[7] = ((n.r[3] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80000000u64;
                n.r[1] = ((n.r[1] as u32) << 10) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.w32(n.r[7] as u32, n.r[1] as u32);
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[2] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = 0x94u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C0AC0;
            }
            0x802C0AC0 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0BC8; return;
                } else {
                    cur_pc = 0x802C0AC8;
                }
            }
            0x802C0AC8 => {
                cyc += 5;
                n.r[9] = n.r16((n.r[4] as u32).wrapping_add(0x4)) as u64;
                n.r[8] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0B38; return;
                } else {
                    cur_pc = 0x802C0ADC;
                }
            }
            0x802C0ADC => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0B48; return;
                } else {
                    cur_pc = 0x802C0AE4;
                }
            }
            0x802C0AE4 => {
                cyc += 6;
                n.r[9] = n.r16(n.r[4] as u32) as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[4] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = n.r8((n.r[4] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[9] != n.r[11];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0B04; return;
                } else {
                    cur_pc = 0x802C0AFC;
                }
            }
            0x802C0AFC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x5Au64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0B14; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C0B04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0b04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0B04 => {
                cyc += 5;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[12] as u32) as u64;
                cur_pc = 0x802C0B14;
            }
            0x802C0B14 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802C0B2C;
                } else {
                    cur_pc = 0x802C0B1C;
                }
            }
            0x802C0B1C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0ADC; return;
                } else {
                    cur_pc = 0x802C0B24;
                }
            }
            0x802C0B24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C0B38;
                } else {
                    cur_pc = 0x802C0B2C;
                }
            }
            0x802C0B2C => {
                cyc += 3;
                n.r[1] = if (n.r[13] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0ADC; return;
                } else {
                    cur_pc = 0x802C0B38;
                }
            }
            0x802C0B38 => {
                cyc += 4;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0AC0; return;
                } else {
                    cur_pc = 0x802C0B48;
                }
            }
            0x802C0B48 => {
                cyc += 5;
                n.r[9] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C0B58;
            }
            0x802C0B58 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0B84; return;
                } else {
                    cur_pc = 0x802C0B60;
                }
            }
            0x802C0B60 => {
                cyc += 3;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0BE0; return;
                } else {
                    cur_pc = 0x802C0B6C;
                }
            }
            0x802C0B6C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C0B74u64;
                n.r[12] = n.r64(n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802C0C64; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0b74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0B74 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w64(n.r[7] as u32, n.r[12]);
                let b_taken = 0u64 == 0u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0B58; return;
                } else {
                    cur_pc = 0x802C0B84;
                }
            }
            0x802C0B84 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C0B94;
            }
            0x802C0B94 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    cur_pc = 0x802C0BC0;
                } else {
                    cur_pc = 0x802C0B9C;
                }
            }
            0x802C0B9C => {
                cyc += 3;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0BE0; return;
                } else {
                    cur_pc = 0x802C0BA8;
                }
            }
            0x802C0BA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C0BB0u64;
                n.r[12] = n.r64(n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x802C0C64; return;
            }
            0x802C0BB0 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w64(n.r[7] as u32, n.r[12]);
                let b_taken = 0u64 == 0u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C0B94; return; }
                    cur_pc = 0x802C0B94;
                } else {
                    cur_pc = 0x802C0BC0;
                }
            }
            0x802C0BC0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0AC0; return;
                } else {
                    cur_pc = 0x802C0BC8;
                }
            }
            0x802C0BC8 => {
                cyc += 7;
                n.r[4] = 0xFFu64;
                n.w16((n.r[3] as u32).wrapping_add(0x4B0), n.r[4] as u16);
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32(n.r[7] as u32, n.r[1] as u32);
                n.w32((n.r[7] as u32).wrapping_add(0x4), 0u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C0BE0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0be0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0BE0 => {
                cyc += 27;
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
                cur_pc = 0x802C0C48;
            }
            0x802C0C48 => {
                cyc += 7;
                n.r[26] = n.r64((n.r[29] as u32).wrapping_add(0xD0));
                n.r[27] = n.r64((n.r[29] as u32).wrapping_add(0xD8));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0xE0));
                n.r[29] = n.r64((n.r[29] as u32).wrapping_add(0xE8));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C0C64 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[3] = 0xFFFFFFFF802F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[2] = 0xCu64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x46C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C0C84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0c84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0C84 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802C0CA4;
                } else {
                    cur_pc = 0x802C0C8C;
                }
            }
            0x802C0C8C => {
                cyc += 5;
                n.r[4] = n.r64(n.r[3] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[12];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C0C84; return; }
                    cur_pc = 0x802C0C84;
                } else {
                    cur_pc = 0x802C0CA0;
                }
            }
            0x802C0CA0 => {
                cyc += 2;
                n.r[12] = n.r64((n.r[3] as u32).wrapping_sub(0x8));
                cur_pc = 0x802C0CA4;
            }
            0x802C0CA4 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C0CBC => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[12]);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[20]);
                n.w8((n.r[1] as u32).wrapping_add(0x7810), 0u64 as u8);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFED0)) as i32 as i64 as u64;
                n.r[12] = 0x1u64;
                cur_pc = 0x802C0D08;
            }
            0x802C0D08 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0E40; return;
                } else {
                    cur_pc = 0x802C0D10;
                }
            }
            0x802C0D10 => {
                cyc += 4;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0xA2A)) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0D3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C0D20; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0d20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0D20 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0xA2B)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802C0D34;
                } else {
                    cur_pc = 0x802C0D2C;
                }
            }
            0x802C0D2C => {
                cyc += 3;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w8((n.r[3] as u32).wrapping_add(0xA2B), n.r[5] as u8);
                cur_pc = 0x802C0D34;
            }
            0x802C0D34 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xA30)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0D08; return;
                } else {
                    cur_pc = 0x802C0D3C;
                }
            }
            0x802C0D3C => {
                cyc += 8;
                n.r[4] = n.r16((n.r[3] as u32).wrapping_add(0xA28)) as u64;
                n.r[9] = n.r32((n.r[3] as u32).wrapping_add(0xA24)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[3] as u32).wrapping_add(0xA20)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[6] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[3] as u32).wrapping_add(0xA28), n.r[4] as u16);
                if b_taken {
                    cur_pc = 0x802C0D70;
                } else {
                    cur_pc = 0x802C0D5C;
                }
            }
            0x802C0D5C => {
                cyc += 5;
                n.r[9] = 0x3u64;
                n.w8((n.r[3] as u32).wrapping_add(0xA2A), 0u64 as u8);
                n.w8((n.r[3] as u32).wrapping_add(0xA2B), n.r[9] as u8);
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xA30)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0D08; return;
                } else {
                    cur_pc = 0x802C0D70;
                }
            }
            0x802C0D70 => {
                cyc += 7;
                n.w32((n.r[3] as u32).wrapping_add(0xA24), n.r[9] as u32);
                n.r[4] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7810), n.r[4] as u8);
                n.r[4] = 0xFFFFFFFFFFFFFFE0u64;
                n.r[31] = 0xFFFFFFFF802C0D8Cu64;
                n.r[5] = 0x20u64;
                n.cycles = cyc; n.pc = 0x802BFB50; return;
            }
            0x802C0D8C => {
                cyc += 4;
                n.r[8] = ((n.r[20] as u32) << 12) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFFFFFFFFE0u64;
                n.r[31] = 0xFFFFFFFF802C0D9Cu64;
                n.r[5] = 0x20u64;
                n.cycles = cyc; n.pc = 0x802BFB50; return;
            }
            0x802C0D9C => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[9] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[10] = ((n.r[20] as u32) << 12) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                n.r[9] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C0DBC;
                } else {
                    cur_pc = 0x802C0DB4;
                }
            }
            0x802C0DB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[3] as u32).wrapping_add(0x9A0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0DC0; return;
                } else {
                    cur_pc = 0x802C0DBC;
                }
            }
            0x802C0DBC => {
                cyc += 2;
                n.r[11] = ((n.r[3] as u32).wrapping_add(0x960)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C0DC0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0dc0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0DC0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C0DC8u64;
                n.cycles = cyc; n.pc = 0x802ACA60; return;
            }
            0x802C0DC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C0DD0u64;
                n.r[18] = n.r[11];
                n.cycles = cyc; n.pc = 0x802AC8CC; return;
            }
            0x802C0DD0 => {
                cyc += 8;
                n.r[1] = 0xFFFFFFFFE7000000u64;
                n.w32(n.r[2] as u32, n.r[1] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), 0u32);
                n.r[7] = 0xFFFFFFFF80360000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x7FA4)) as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x802C0DF8;
                } else {
                    cur_pc = 0x802C0DF0;
                }
            }
            0x802C0DF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = ((n.r[3] as u32).wrapping_add(0x9A0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C0DFC;
                } else {
                    cur_pc = 0x802C0DF8;
                }
            }
            0x802C0DF8 => {
                cyc += 2;
                n.r[7] = ((n.r[3] as u32).wrapping_add(0x960)) as i32 as i64 as u64;
                cur_pc = 0x802C0DFC;
            }
            0x802C0DFC => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFFFFEF0000u64;
                n.r[6] = 0xFFFFFFFF80000000u64;
                n.r[1] = n.r[1] | 0xCu64;
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 10) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[7] as u32);
                n.w32(n.r[2] as u32, n.r[1] as u32);
                n.r[7] = ((n.r[3] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x6000000u64;
                n.w32(n.r[2] as u32, n.r[1] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), n.r[7] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xA30)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C0D08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C0E40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0e40(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0E40 => {
                cyc += 19;
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32(n.r[2] as u32, n.r[1] as u32);
                n.w32((n.r[2] as u32).wrapping_add(0x4), 0u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0e8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0E8C => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[2]);
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = n.r64((n.r[2] as u32).wrapping_add(0x4A90));
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[1]);
                n.r[2] = n.r[2] & 0x440u64;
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
                cur_pc = 0x802C0F0C;
            }
            0x802C0F0C => {
                cyc += 4;
                n.w64((n.r[29] as u32).wrapping_add(0xE0), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                let b_taken = n.r[2] != 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1190; return;
                } else {
                    cur_pc = 0x802C0F1C;
                }
            }
            0x802C0F1C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF80300000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x5E38)) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[25] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C0F28; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0f28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0F28 => {
                cyc += 3;
                n.r[4] = n.r16(n.r[2] as u32) as i16 as i64 as u64;
                let b_taken = n.r[3] == n.r[4];
                if b_taken {
                    cur_pc = 0x802C0F44;
                } else {
                    cur_pc = 0x802C0F34;
                }
            }
            0x802C0F34 => {
                cyc += 2;
                let b_taken = (n.r[4] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1190; return;
                } else {
                    cur_pc = 0x802C0F3C;
                }
            }
            0x802C0F3C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C0F28; return; }
                    cur_pc = 0x802C0F28;
                } else {
                    cur_pc = 0x802C0F44;
                }
            }
            0x802C0F44 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFED0)) as i32 as i64 as u64;
                n.r[4] = 0x1u64;
                cur_pc = 0x802C0F50;
            }
            0x802C0F50 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1190; return;
                } else {
                    cur_pc = 0x802C0F58;
                }
            }
            0x802C0F58 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0xA2A)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802C0F70;
                } else {
                    cur_pc = 0x802C0F64;
                }
            }
            0x802C0F64 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0xA2B)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802C0F7C;
                } else {
                    cur_pc = 0x802C0F70;
                }
            }
            0x802C0F70 => {
                cyc += 3;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xA30)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C0F50; return; }
                    cur_pc = 0x802C0F50;
                } else {
                    cur_pc = 0x802C0F7C;
                }
            }
            0x802C0F7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C0F84u64;
                n.r[2] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C1214; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c0f84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C0F84 => {
                cyc += 24;
                n.r[1] = 0xFFFFFFFFFFEF0000u64;
                n.r[1] = n.r[1] | 0x9u64;
                n.r[4] = ((n.r[2] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[7] = ((n.r[3] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80000000u64;
                n.r[1] = ((n.r[1] as u32) << 10) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.w32(n.r[7] as u32, n.r[1] as u32);
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[4] = ((n.r[3] as u32).wrapping_add(0x9E0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFEF0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0xBu64;
                n.r[1] = ((n.r[1] as u32) << 10) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_add(0xC), n.r[4] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.w32(n.r[7] as u32, n.r[1] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4780)) as i32 as i64 as u64;
                n.r[5] = 0x6u64;
                cur_pc = 0x802C0FE0;
            }
            0x802C0FE0 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1000; return;
                } else {
                    cur_pc = 0x802C0FE8;
                }
            }
            0x802C0FE8 => {
                cyc += 6;
                n.r[9] = n.r64(n.r[4] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[7] as u32).wrapping_sub(0x8), n.r[9]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C0FE0; return; }
                    cur_pc = 0x802C0FE0;
                } else {
                    n.cycles = cyc; n.pc = 0x802C1000; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1000(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1000 => {
                cyc += 13;
                n.r[4] = 0xCu64;
                n.r[1] = 0x1040000u64;
                n.r[4] = ((n.r[4] as u32) << 24) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x40u64;
                n.w32(n.r[7] as u32, n.r[1] as u32);
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[2] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = 0x121u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C1030;
            }
            0x802C1030 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1130; return;
                } else {
                    cur_pc = 0x802C1038;
                }
            }
            0x802C1038 => {
                cyc += 5;
                n.r[9] = n.r16((n.r[4] as u32).wrapping_add(0x4)) as u64;
                n.r[8] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C10A8; return;
                } else {
                    cur_pc = 0x802C104C;
                }
            }
            0x802C104C => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C10B8; return;
                } else {
                    cur_pc = 0x802C1054;
                }
            }
            0x802C1054 => {
                cyc += 6;
                n.r[9] = n.r16(n.r[4] as u32) as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[4] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = n.r8((n.r[4] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[9] != n.r[11];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C1074;
                } else {
                    cur_pc = 0x802C106C;
                }
            }
            0x802C106C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x5Au64;
                if b_taken {
                    cur_pc = 0x802C1084;
                } else {
                    cur_pc = 0x802C1074;
                }
            }
            0x802C1074 => {
                cyc += 5;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[12] as u32) as u64;
                cur_pc = 0x802C1084;
            }
            0x802C1084 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C109C; return;
                } else {
                    cur_pc = 0x802C108C;
                }
            }
            0x802C108C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C104C; return; }
                    cur_pc = 0x802C104C;
                } else {
                    cur_pc = 0x802C1094;
                }
            }
            0x802C1094 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C10A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C109C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c109c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C109C => {
                cyc += 3;
                n.r[1] = if (n.r[13] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C104C; return;
                } else {
                    cur_pc = 0x802C10A8;
                }
            }
            0x802C10A8 => {
                cyc += 4;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1030; return;
                } else {
                    cur_pc = 0x802C10B8;
                }
            }
            0x802C10B8 => {
                cyc += 5;
                n.r[9] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C10C8;
            }
            0x802C10C8 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    cur_pc = 0x802C10F0;
                } else {
                    cur_pc = 0x802C10D0;
                }
            }
            0x802C10D0 => {
                cyc += 3;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1190; return;
                } else {
                    cur_pc = 0x802C10DC;
                }
            }
            0x802C10DC => {
                cyc += 5;
                n.r[12] = n.r64(n.r[9] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[7] as u32).wrapping_sub(0x8), n.r[12]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C10C8; return; }
                    cur_pc = 0x802C10C8;
                } else {
                    cur_pc = 0x802C10F0;
                }
            }
            0x802C10F0 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C1100;
            }
            0x802C1100 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1128; return;
                } else {
                    cur_pc = 0x802C1108;
                }
            }
            0x802C1108 => {
                cyc += 3;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1190; return;
                } else {
                    cur_pc = 0x802C1114;
                }
            }
            0x802C1114 => {
                cyc += 5;
                n.r[12] = n.r64(n.r[9] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[7] as u32).wrapping_sub(0x8), n.r[12]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1100; return; }
                    cur_pc = 0x802C1100;
                } else {
                    n.cycles = cyc; n.pc = 0x802C1128; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1128(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1128 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1030; return;
                } else {
                    cur_pc = 0x802C1130;
                }
            }
            0x802C1130 => {
                cyc += 25;
                n.r[4] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFBD000000u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r16(n.r[5] as u32) as i16 as i64 as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0xA24), 0u32);
                n.r[5] = ((n.r[5] as u32) << 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[4] = 0x1u64;
                n.w32((n.r[3] as u32).wrapping_add(0xA20), n.r[5] as u32);
                n.w16((n.r[3] as u32).wrapping_add(0xA28), 0u64 as u16);
                n.w8((n.r[3] as u32).wrapping_add(0xA2A), n.r[4] as u8);
                n.w32((n.r[7] as u32).wrapping_sub(0x8), n.r[1] as u32);
                n.r[1] = 0x0u64;
                n.w32((n.r[7] as u32).wrapping_sub(0x4), n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32(n.r[7] as u32, n.r[1] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[7] as u32).wrapping_sub(0x4), 0u32);
                cur_pc = 0x802C1190;
            }
            0x802C1190 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.cycles = cyc; n.pc = 0x802C11B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c11b0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C11B0 => {
                cyc += 25;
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
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1214(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1214 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[11]);
                n.r[4] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[11] = ((n.r[3] as u32).wrapping_add(0x9E0)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[4] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r16(n.r[5] as u32) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[5] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[5] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[5] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFF9C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFFF9C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w16((n.r[11] as u32).wrapping_sub(0x10), n.r[6] as u16);
                n.w16((n.r[11] as u32).wrapping_sub(0xE), n.r[10] as u16);
                n.w16((n.r[11] as u32).wrapping_sub(0xC), n.r[7] as u16);
                n.w16(n.r[11] as u32, n.r[8] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x4), n.r[7] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x10), n.r[6] as u16);
                n.cycles = cyc; n.pc = 0x802C1294; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1294(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1294 => {
                cyc += 19;
                n.w16((n.r[11] as u32).wrapping_add(0x12), n.r[10] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x14), n.r[9] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x20), n.r[8] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x22), n.r[10] as u16);
                n.w16((n.r[11] as u32).wrapping_add(0x24), n.r[9] as u16);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C12E0 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[18] = 0xFFFFFFFF803F0000u64;
                n.r[21] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[16] = n.r[4];
                n.r[17] = n.r[5];
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x1BE0)) as i32 as i64 as u64;
                n.r[19] = 0x2u64;
                n.r[21] = n.r32((n.r[21] as u32).wrapping_add(0x7658)) as i32 as i64 as u64;
                cur_pc = 0x802C1304;
            }
            0x802C1304 => {
                cyc += 2;
                let b_taken = n.r[19] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1424; return;
                } else {
                    cur_pc = 0x802C130C;
                }
            }
            0x802C130C => {
                cyc += 4;
                n.r[20] = n.r8((n.r[18] as u32).wrapping_add(0x470)) as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[20] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1334; return;
                } else {
                    cur_pc = 0x802C131C;
                }
            }
            0x802C131C => {
                cyc += 3;
                n.r[20] = n.r8((n.r[18] as u32).wrapping_add(0x472)) as u64;
                let b_taken = n.r[20] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1400; return;
                } else {
                    cur_pc = 0x802C1328;
                }
            }
            0x802C1328 => {
                cyc += 3;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[18] as u32).wrapping_add(0x472), n.r[20] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1400; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C1334; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1334(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1334 => {
                cyc += 6;
                n.r[7] = n.r16((n.r[18] as u32).wrapping_add(0x46C)) as u64;
                n.r[4] = n.r16((n.r[18] as u32).wrapping_add(0x46E)) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[7] as i64) < (901i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C1358;
                } else {
                    cur_pc = 0x802C134C;
                }
            }
            0x802C134C => {
                cyc += 3;
                n.w16((n.r[18] as u32).wrapping_add(0x46E), n.r[4] as u16);
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[18] as u32).wrapping_add(0x46C), n.r[7] as u16);
                if b_taken {
                    cur_pc = 0x802C136C;
                } else {
                    cur_pc = 0x802C1358;
                }
            }
            0x802C1358 => {
                cyc += 5;
                n.r[4] = n.r8((n.r[18] as u32).wrapping_add(0x471)) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w8((n.r[18] as u32).wrapping_add(0x471), n.r[4] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C140C; return;
                } else {
                    cur_pc = 0x802C136C;
                }
            }
            0x802C136C => {
                cyc += 2;
                n.r[9] = n.r16((n.r[18] as u32).wrapping_add(0x46A)) as u64;
                cur_pc = 0x802C1370;
            }
            0x802C1370 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[18] as u32).wrapping_add(0x464)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[18] as u32).wrapping_add(0x466)) as i16 as i64 as u64;
                n.r[6] = n.r16((n.r[18] as u32).wrapping_add(0x468)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[21] as u32);
                n.r[31] = 0xFFFFFFFF802C138Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8026A454; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c138c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C138C => {
                cyc += 30;
                n.r[1] = 0xFFFFFFFFFFEF0000u64;
                n.r[1] = n.r[1] | 0x9u64;
                n.r[4] = n.r32((n.r[18] as u32).wrapping_add(0x460)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32) << 10) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.r[9] = 0xFFFFFFFF80000000u64;
                n.w32(n.r[16] as u32, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFFFEF0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[1] = n.r[1] | 0x9u64;
                n.r[1] = ((n.r[1] as u32) << 10) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.w32((n.r[17] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.w32(n.r[17] as u32, n.r[1] as u32);
                n.r[4] = ((n.r[18] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w32((n.r[16] as u32).wrapping_add(0xC), n.r[4] as u32);
                n.r[1] = 0x6000000u64;
                n.w32((n.r[16] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[4] = ((n.r[18] as u32).wrapping_add(0x230)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[17] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[17] as u32).wrapping_sub(0x8), n.r[1] as u32);
                cur_pc = 0x802C1400;
            }
            0x802C1400 => {
                cyc += 3;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x478)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1304; return;
                } else {
                    cur_pc = 0x802C140C;
                }
            }
            0x802C140C => {
                cyc += 6;
                n.r[20] = 0x3u64;
                n.w8((n.r[18] as u32).wrapping_add(0x470), 0u64 as u8);
                n.w8((n.r[18] as u32).wrapping_add(0x472), n.r[20] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x478)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1304; return;
                } else {
                    cur_pc = 0x802C1424;
                }
            }
            0x802C1424 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r[16];
                n.r[5] = n.r[17];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1438(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1438 => {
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
                cur_pc = 0x802C14B8;
            }
            0x802C14B8 => {
                cyc += 4;
                n.r[2] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1850; return;
                } else {
                    cur_pc = 0x802C14C8;
                }
            }
            0x802C14C8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C14D0u64;
                n.cycles = cyc; n.pc = 0x802C1A28; return;
            }
            0x802C14D0 => {
                cyc += 2;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1850; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C14D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c14d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C14D8 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1BE0)) as i32 as i64 as u64;
                n.r[4] = 0x2u64;
                n.r[6] = 0x2000000u64;
                cur_pc = 0x802C14E8;
            }
            0x802C14E8 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1850; return;
                } else {
                    cur_pc = 0x802C14F0;
                }
            }
            0x802C14F0 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0x470)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    cur_pc = 0x802C1508;
                } else {
                    cur_pc = 0x802C14FC;
                }
            }
            0x802C14FC => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0x472)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802C1518;
                } else {
                    cur_pc = 0x802C1508;
                }
            }
            0x802C1508 => {
                cyc += 4;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x478)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C14E8; return; }
                    cur_pc = 0x802C14E8;
                } else {
                    cur_pc = 0x802C1518;
                }
            }
            0x802C1518 => {
                cyc += 19;
                n.r[7] = ((n.r[2] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x460), n.r[7] as u32);
                n.r[7] = ((n.r[3] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.r[1] = 0x1040000u64;
                n.r[1] = n.r[1] | 0x40u64;
                n.r[14] = ((n.r[3] as u32).wrapping_add(0x230)) as i32 as i64 as u64;
                n.w32(n.r[7] as u32, n.r[1] as u32);
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[6] as u32);
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[6] as u32);
                n.w32(n.r[14] as u32, n.r[1] as u32);
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[2] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = 0x43u64;
                n.r[15] = 0x43u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C1560;
            }
            0x802C1560 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1660; return;
                } else {
                    cur_pc = 0x802C1568;
                }
            }
            0x802C1568 => {
                cyc += 5;
                n.r[9] = n.r16((n.r[4] as u32).wrapping_add(0x4)) as u64;
                n.r[8] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C15D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C157C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c157c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C157C => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802C15E8;
                } else {
                    cur_pc = 0x802C1584;
                }
            }
            0x802C1584 => {
                cyc += 6;
                n.r[9] = n.r16(n.r[4] as u32) as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[4] as u32).wrapping_add(0x2)) as u64;
                n.r[13] = n.r8((n.r[4] as u32).wrapping_add(0x3)) as u64;
                let b_taken = n.r[9] != n.r[11];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C15A4;
                } else {
                    cur_pc = 0x802C159C;
                }
            }
            0x802C159C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = 0x5Au64;
                if b_taken {
                    cur_pc = 0x802C15B4;
                } else {
                    cur_pc = 0x802C15A4;
                }
            }
            0x802C15A4 => {
                cyc += 5;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[12] as u32) as u64;
                cur_pc = 0x802C15B4;
            }
            0x802C15B4 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802C15CC;
                } else {
                    cur_pc = 0x802C15BC;
                }
            }
            0x802C15BC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C157C; return; }
                    cur_pc = 0x802C157C;
                } else {
                    cur_pc = 0x802C15C4;
                }
            }
            0x802C15C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802C15D8;
                } else {
                    cur_pc = 0x802C15CC;
                }
            }
            0x802C15CC => {
                cyc += 3;
                n.r[1] = if (n.r[13] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C157C; return; }
                    cur_pc = 0x802C157C;
                } else {
                    cur_pc = 0x802C15D8;
                }
            }
            0x802C15D8 => {
                cyc += 4;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1560; return;
                } else {
                    cur_pc = 0x802C15E8;
                }
            }
            0x802C15E8 => {
                cyc += 5;
                n.r[9] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[4] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C15F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c15f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C15F8 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    cur_pc = 0x802C1620;
                } else {
                    cur_pc = 0x802C1600;
                }
            }
            0x802C1600 => {
                cyc += 3;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1850; return;
                } else {
                    cur_pc = 0x802C160C;
                }
            }
            0x802C160C => {
                cyc += 5;
                n.r[12] = n.r64(n.r[9] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[7] as u32).wrapping_sub(0x8), n.r[12]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C15F8; return; }
                    cur_pc = 0x802C15F8;
                } else {
                    cur_pc = 0x802C1620;
                }
            }
            0x802C1620 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[4] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C1630;
            }
            0x802C1630 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    cur_pc = 0x802C1658;
                } else {
                    cur_pc = 0x802C1638;
                }
            }
            0x802C1638 => {
                cyc += 3;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1850; return;
                } else {
                    cur_pc = 0x802C1644;
                }
            }
            0x802C1644 => {
                cyc += 5;
                n.r[12] = n.r64(n.r[9] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w64((n.r[14] as u32).wrapping_sub(0x8), n.r[12]);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1630; return; }
                    cur_pc = 0x802C1630;
                } else {
                    cur_pc = 0x802C1658;
                }
            }
            0x802C1658 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1560; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C1660; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1660(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1660 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFFBD000000u64;
                n.w32(n.r[7] as u32, n.r[1] as u32);
                n.r[1] = 0x0u64;
                n.w32((n.r[7] as u32).wrapping_add(0x4), n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[7] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.w32((n.r[7] as u32).wrapping_add(0xC), 0u32);
                n.r[1] = 0xFFFFFFFFBD000000u64;
                n.w32(n.r[14] as u32, n.r[1] as u32);
                n.r[1] = 0x0u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[1] as u32);
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.w32((n.r[14] as u32).wrapping_add(0xC), 0u32);
                n.r[6] = 0x1u64;
                n.w8((n.r[3] as u32).wrapping_add(0x470), n.r[6] as u8);
                n.w16((n.r[3] as u32).wrapping_add(0x46C), 0u64 as u16);
                n.w16((n.r[3] as u32).wrapping_add(0x46E), n.r[6] as u16);
                n.w8((n.r[3] as u32).wrapping_add(0x471), 0u64 as u8);
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.w16((n.r[3] as u32).wrapping_add(0x466), n.r[5] as u16);
                n.r[8] = n.r32((n.r[2] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[7] = ((n.r[6] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[8] as u32) as i16 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803A0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C16E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c16e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C16E0 => {
                cyc += 23;
                n.w16((n.r[3] as u32).wrapping_add(0x464), n.r[11] as u16);
                n.r[12] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[3] as u32).wrapping_add(0x468), n.r[12] as u16);
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x73F0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 5) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x73F8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[15] as u32);
                n.r[12] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.r[16] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_w(32, 0, 0);
                n.fpu_mtc1(2, n.r[16] as u32);
                n.r[1] = if (n.r[13] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                n.r[2] = n.r[3];
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 0);
                n.fpu_s(2, 2, 2, 2);
                n.fpu_s(0, 0, 0, 2);
                let b_taken = n.r[1] != 0u64;
                n.fpu_s(4, 0, 0, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C17BC; return;
                } else {
                    cur_pc = 0x802C173C;
                }
            }
            0x802C173C => {
                cyc += 3;
                n.r[1] = if (n.r[14] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1780; return;
                } else {
                    cur_pc = 0x802C1748;
                }
            }
            0x802C1748 => {
                cyc += 12;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[13] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802C1778u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802C1778 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C183C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C1780; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1780(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1780 => {
                cyc += 12;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[12] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802C17B0u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802C17B0 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C183C; return;
                } else {
                    cur_pc = 0x802C17BC;
                }
            }
            0x802C17BC => {
                cyc += 3;
                n.r[1] = if (n.r[14] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802C1804;
                } else {
                    cur_pc = 0x802C17C8;
                }
            }
            0x802C17C8 => {
                cyc += 12;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[11] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802C17F8u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802C17F8 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C183C; return;
                } else {
                    cur_pc = 0x802C1804;
                }
            }
            0x802C1804 => {
                cyc += 12;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[14] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802C1834u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1834(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1834 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0xC00)) as i32 as i64 as u64;
                cur_pc = 0x802C183C;
            }
            0x802C183C => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0xFFFFFC00)) as i32 as i64 as u64;
                let b_taken = (n.r[30] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802C184C;
                } else {
                    cur_pc = 0x802C1848;
                }
            }
            0x802C1848 => {
                cyc += 2;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802C184C;
            }
            0x802C184C => {
                cyc += 2;
                n.w16((n.r[2] as u32).wrapping_add(0x46A), n.r[30] as u16);
                cur_pc = 0x802C1850;
            }
            0x802C1850 => {
                cyc += 31;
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
                n.cycles = cyc; n.pc = 0x802C18C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c18c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C18C8 => {
                cyc += 2;
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0xF0));
                cur_pc = 0x802C18CC;
            }
            0x802C18CC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C18D4 => {
                cyc += 28;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF78)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[25]);
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[15]);
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[2] = ((n.r[11] as u32) >> 11) as i32 as i64 as u64;
                n.r[3] = ((n.r[12] as u32) >> 11) as i32 as i64 as u64;
                n.r[4] = ((n.r[13] as u32) >> 11) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 5) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                cur_pc = 0x802C1940;
            }
            0x802C1940 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C19DC; return;
                } else {
                    cur_pc = 0x802C1948;
                }
            }
            0x802C1948 => {
                cyc += 5;
                n.r[6] = n.r32((n.r[25] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[25] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C195Cu64;
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            0x802C195C => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C19D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C1964; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1964(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1964 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C19D4;
                } else {
                    cur_pc = 0x802C1974;
                }
            }
            0x802C1974 => {
                cyc += 4;
                n.r[12] = n.r8((n.r[25] as u32).wrapping_add(0xE9)) as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[11] = 0x1u64;
                cur_pc = 0x802C1980;
            }
            0x802C1980 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x802C19D4;
                } else {
                    cur_pc = 0x802C1988;
                }
            }
            0x802C1988 => {
                cyc += 5;
                n.r[13] = n.r8(n.r[15] as u32) as u64;
                n.r[1] = 0x64u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C19C8;
                } else {
                    cur_pc = 0x802C199C;
                }
            }
            0x802C199C => {
                cyc += 6;
                n.r[6] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[7] = n.r[14];
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x4)) as u64;
                n.divu(n.r[7] as u32, n.r[6] as u32);
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    cur_pc = 0x802C19B8;
                } else {
                    cur_pc = 0x802C19B4;
                }
            }
            0x802C19B4 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802C19B4); return;
            }
            0x802C19B8 => {
                cyc += 4;
                n.r[7] = n.lo;
                n.r[6] = n.lo;
                n.r[31] = 0xFFFFFFFF802C19C8u64;
                n.cycles = cyc; n.pc = 0x802BC888; return;
            }
            0x802C19C8 => {
                cyc += 3;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1980; return; }
                    cur_pc = 0x802C1980;
                } else {
                    cur_pc = 0x802C19D4;
                }
            }
            0x802C19D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1940; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802C19DC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c19dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C19DC => {
                cyc += 19;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C1A28 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.r[2] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 1) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[2] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[6] = n.r16(n.r[2] as u32) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r16(n.r[4] as u32) as i16 as i64 as u64;
                cur_pc = 0x802C1A60;
            }
            0x802C1A60 => {
                cyc += 2;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1A84; return;
                } else {
                    cur_pc = 0x802C1A68;
                }
            }
            0x802C1A68 => {
                cyc += 4;
                n.r[7] = n.r16(n.r[5] as u32) as i16 as i64 as u64;
                n.r[1] = if (n.r[7] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1A84; return;
                } else {
                    cur_pc = 0x802C1A78;
                }
            }
            0x802C1A78 => {
                cyc += 3;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1A60; return; }
                    cur_pc = 0x802C1A60;
                } else {
                    n.cycles = cyc; n.pc = 0x802C1A84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1a84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1A84 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C1AA0 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[3] = 0x1u64;
                cur_pc = 0x802C1AD0;
            }
            0x802C1AD0 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    cur_pc = 0x802C1AFC;
                } else {
                    cur_pc = 0x802C1AD8;
                }
            }
            0x802C1AD8 => {
                cyc += 4;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0xEB)) as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1AD0; return; }
                    cur_pc = 0x802C1AD0;
                } else {
                    cur_pc = 0x802C1AE8;
                }
            }
            0x802C1AE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C1AF0u64;
                n.cycles = cyc; n.pc = 0x802BD064; return;
            }
            0x802C1AF0 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1AD0; return; }
                    cur_pc = 0x802C1AD0;
                } else {
                    cur_pc = 0x802C1AF8;
                }
            }
            0x802C1AF8 => {
                cyc += 2;
                n.r[3] = 0x0u64;
                cur_pc = 0x802C1AFC;
            }
            0x802C1AFC => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[3];
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1b1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1B1C => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[8]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[11]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[3] = 0x0u64;
                cur_pc = 0x802C1B4C;
            }
            0x802C1B4C => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    cur_pc = 0x802C1B7C;
                } else {
                    cur_pc = 0x802C1B54;
                }
            }
            0x802C1B54 => {
                cyc += 4;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0xEB)) as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1B4C; return; }
                    cur_pc = 0x802C1B4C;
                } else {
                    cur_pc = 0x802C1B64;
                }
            }
            0x802C1B64 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C1B6Cu64;
                n.cycles = cyc; n.pc = 0x802BD064; return;
            }
            0x802C1B6C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1B4C; return; }
                    cur_pc = 0x802C1B4C;
                } else {
                    cur_pc = 0x802C1B74;
                }
            }
            0x802C1B74 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1B4C; return; }
                    cur_pc = 0x802C1B4C;
                } else {
                    cur_pc = 0x802C1B7C;
                }
            }
            0x802C1B7C => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r[3];
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1b9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1B9C => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[16] = 0xFFFFFFFF803F0000u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFF6DC)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFF6E0)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFF6E4)) as i32 as i64 as u64;
                n.r[18] = 0x980000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[18] = n.r[18] | 0x967Fu64;
                cur_pc = 0x802C1C04;
            }
            0x802C1C04 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1C98; return;
                } else {
                    cur_pc = 0x802C1C0C;
                }
            }
            0x802C1C0C => {
                cyc += 3;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0xEB)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1C04; return; }
                    cur_pc = 0x802C1C04;
                } else {
                    cur_pc = 0x802C1C18;
                }
            }
            0x802C1C18 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0xEA)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1C04; return; }
                    cur_pc = 0x802C1C04;
                } else {
                    cur_pc = 0x802C1C24;
                }
            }
            0x802C1C24 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C1C34u64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802C1C34 => {
                cyc += 3;
                n.r[1] = if (n.r[17] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1C04; return; }
                    cur_pc = 0x802C1C04;
                } else {
                    cur_pc = 0x802C1C40;
                }
            }
            0x802C1C40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C1C48u64;
                n.cycles = cyc; n.pc = 0x802BD064; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1c48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1C48 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1C04; return;
                } else {
                    cur_pc = 0x802C1C50;
                }
            }
            0x802C1C50 => {
                cyc += 3;
                n.r[1] = if (n.r[13] as i64) < (n.r[16] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802C1C6C;
                } else {
                    cur_pc = 0x802C1C5C;
                }
            }
            0x802C1C5C => {
                cyc += 4;
                n.r[2] = n.r32((n.r[8] as u32).wrapping_sub(0xF0)) as i32 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1C04; return;
                } else {
                    cur_pc = 0x802C1C6C;
                }
            }
            0x802C1C6C => {
                cyc += 11;
                n.r[11] = n.r32((n.r[8] as u32).wrapping_sub(0xD4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = n.r[17];
                n.w32((n.r[1] as u32).wrapping_add(0x7670), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7674), n.r[12] as u32);
                n.r[13] = n.r32((n.r[8] as u32).wrapping_sub(0xD0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[19] = ((n.r[8] as u32).wrapping_add(0xFFFFFF04)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7678), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1C04; return;
                } else {
                    cur_pc = 0x802C1C98;
                }
            }
            0x802C1C98 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[9] = 0xFFFFFFFF803A0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC800)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x36C0)) as u64;
                cur_pc = 0x802C1CA8;
            }
            0x802C1CA8 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1CF8; return;
                } else {
                    cur_pc = 0x802C1CB0;
                }
            }
            0x802C1CB0 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x26)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1CEC; return;
                } else {
                    cur_pc = 0x802C1CBC;
                }
            }
            0x802C1CBC => {
                cyc += 4;
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C1CCCu64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802C1CCC => {
                cyc += 3;
                n.r[1] = if (n.r[17] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1CEC; return;
                } else {
                    cur_pc = 0x802C1CD8;
                }
            }
            0x802C1CD8 => {
                cyc += 6;
                n.w32((n.r[1] as u32).wrapping_add(0x7670), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7678), n.r[13] as u32);
                n.r[19] = n.r[8];
                n.r[18] = n.r[17];
                n.cycles = cyc; n.pc = 0x802C1CEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1cec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1CEC => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1CA8; return;
                } else {
                    cur_pc = 0x802C1CF8;
                }
            }
            0x802C1CF8 => {
                cyc += 3;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x6480)) as i32 as i64 as u64;
                cur_pc = 0x802C1D00;
            }
            0x802C1D00 => {
                cyc += 4;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x15)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1D98; return;
                } else {
                    cur_pc = 0x802C1D10;
                }
            }
            0x802C1D10 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1D90; return;
                } else {
                    cur_pc = 0x802C1D20;
                }
            }
            0x802C1D20 => {
                cyc += 4;
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[8] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802C1D30u64;
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABCDC; return;
            }
            0x802C1D30 => {
                cyc += 3;
                n.r[1] = if (n.r[17] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[16] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1D90; return;
                } else {
                    cur_pc = 0x802C1D3C;
                }
            }
            0x802C1D3C => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1D90; return;
                } else {
                    cur_pc = 0x802C1D44;
                }
            }
            0x802C1D44 => {
                cyc += 2;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802C1D48;
            }
            0x802C1D48 => {
                cyc += 4;
                n.r[12] = n.r8(n.r[11] as u32) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1D90; return;
                } else {
                    cur_pc = 0x802C1D58;
                }
            }
            0x802C1D58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C1D60u64;
                n.cycles = cyc; n.pc = 0x8029D210; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1d60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1D60 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802C1D70;
                } else {
                    cur_pc = 0x802C1D68;
                }
            }
            0x802C1D68 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1D48; return;
                } else {
                    cur_pc = 0x802C1D70;
                }
            }
            0x802C1D70 => {
                cyc += 9;
                n.r[11] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[19] = n.r[8];
                n.w32((n.r[1] as u32).wrapping_add(0x7670), n.r[11] as u32);
                n.r[13] = n.r32((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = n.r[17];
                n.w32((n.r[1] as u32).wrapping_add(0x7678), n.r[13] as u32);
                cur_pc = 0x802C1D90;
            }
            0x802C1D90 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1D00; return;
                } else {
                    cur_pc = 0x802C1D98;
                }
            }
            0x802C1D98 => {
                cyc += 14;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7660), n.r[18] as u32);
                n.r[2] = n.r[18];
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1dd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1DD0 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.r[9] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[16] = 0u64;
                n.r[17] = 0u64;
                n.r[18] = 0u64;
                cur_pc = 0x802C1E18;
            }
            0x802C1E18 => {
                cyc += 2;
                let b_taken = n.r[8] == n.r[9];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1E94; return;
                } else {
                    cur_pc = 0x802C1E20;
                }
            }
            0x802C1E20 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                n.r[12] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C1E40;
                } else {
                    cur_pc = 0x802C1E28;
                }
            }
            0x802C1E28 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[8] as u32).wrapping_add(0xEB)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1E8C; return;
                } else {
                    cur_pc = 0x802C1E34;
                }
            }
            0x802C1E34 => {
                cyc += 4;
                n.r[2] = n.r32((n.r[8] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7684), n.r[2] as u32);
                cur_pc = 0x802C1E40;
            }
            0x802C1E40 => {
                cyc += 4;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x4)) as u64;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1E8C; return;
                } else {
                    cur_pc = 0x802C1E50;
                }
            }
            0x802C1E50 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1E5C; return;
                } else {
                    cur_pc = 0x802C1E58;
                }
            }
            0x802C1E58 => {
                cyc += 2;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C1E5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1e5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1E5C => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0xEA)) as u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x7688)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | n.r[2];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802C1E18; return;
                } else {
                    cur_pc = 0x802C1E74;
                }
            }
            0x802C1E74 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    cur_pc = 0x802C1E84;
                } else {
                    cur_pc = 0x802C1E80;
                }
            }
            0x802C1E80 => {
                cyc += 2;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x802C1E84;
            }
            0x802C1E84 => {
                cyc += 3;
                n.r[20] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802C1E8C;
            }
            0x802C1E8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1E18; return;
                } else {
                    cur_pc = 0x802C1E94;
                }
            }
            0x802C1E94 => {
                cyc += 19;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[19] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x146E), n.r[16] as u8);
                n.r[19] = ((n.r[19] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.w8((n.r[19] as u32).wrapping_add(0x8), n.r[17] as u8);
                n.w32(n.r[19] as u32, n.r[18] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.w32((n.r[1] as u32).wrapping_add(0x7688), 0u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1ee0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1EE0 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8074)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802C1F04;
            }
            0x802C1F04 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802C1F1C;
                } else {
                    cur_pc = 0x802C1F0C;
                }
            }
            0x802C1F0C => {
                cyc += 4;
                n.r[11] = n.r16(n.r[10] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1F04; return; }
                    cur_pc = 0x802C1F04;
                } else {
                    cur_pc = 0x802C1F1C;
                }
            }
            0x802C1F1C => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = ((n.r[10] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802C1F30 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[18]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF8074)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802C1F58;
            }
            0x802C1F58 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C1F70; return;
                } else {
                    cur_pc = 0x802C1F60;
                }
            }
            0x802C1F60 => {
                cyc += 4;
                n.r[11] = n.r16(n.r[10] as u32) as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802C1F58; return; }
                    cur_pc = 0x802C1F58;
                } else {
                    n.cycles = cyc; n.pc = 0x802C1F70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802c1f70(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802C1F70 => {
                cyc += 10;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[13] as u32) as u64;
                n.r[14] = n.r[10];
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                n.r[12] = n.r16(n.r[11] as u32) as u64;
                if b_taken {
                    cur_pc = 0x802C1FA8;
                } else {
                    cur_pc = 0x802C1F98;
                }
            }
            0x802C1F98 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7824)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802C1FB4;
                } else {
                    cur_pc = 0x802C1FA8;
                }
            }
            0x802C1FA8 => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF803F0000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x7820)) as i32 as i64 as u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                cur_pc = 0x802C1FB4;
            }
            0x802C1FB4 => {
                cyc += 5;
                n.r[11] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r[6];
                n.r[9] = n.r[7];
                n.r[31] = 0xFFFFFFFF802C1FC8u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACA60; return;
            }
            0x802C1FC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802C1FD0u64;
                n.r[18] = n.r[11];
                n.cycles = cyc; n.pc = 0x802AC8CC; return;
            }
            0x802C1FD0 => {
                cyc += 6;
                n.r[8] = ((n.r[8] as i32) >> 11) as i64 as u64;
                n.r[9] = ((n.r[9] as i32) >> 11) as i64 as u64;
                n.r[10] = ((n.r[10] as i32) >> 11) as i64 as u64;
                n.r[13] = n.r32((n.r[14] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                cur_pc = 0x802C1FE4;
            }
            0x802C1FE4 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C2040; return;
                } else {
                    cur_pc = 0x802C1FEC;
                }
            }
            0x802C1FEC => {
                cyc += 4;
                n.r[2] = n.r32((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C2008; return;
                } else {
                    cur_pc = 0x802C1FFC;
                }
            }
            0x802C1FFC => {
                cyc += 4;
                n.w32((n.r[15] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.w32((n.r[15] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x802C2008; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

