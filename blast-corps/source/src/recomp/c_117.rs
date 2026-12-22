// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802D0F88 {
            if v_pc < 0x802D0784 {
                if v_pc < 0x802D03E0 {
                    if v_pc < 0x802D01E0 {
                        if v_pc >= 0x802D0044 && v_pc <= 0x802D00C4 { f_802d0044(n); }
                        else                         if v_pc >= 0x802D00C8 && v_pc <= 0x802D0134 { f_802d00c8(n); }
                        else                         if v_pc >= 0x802D014C && v_pc <= 0x802D01CC { f_802d014c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D01E0 && v_pc <= 0x802D0220 { f_802d01e0(n); }
                        else                         if v_pc >= 0x802D0228 && v_pc <= 0x802D0228 { f_802d0228(n); }
                        else                         if v_pc >= 0x802D02A4 && v_pc <= 0x802D0338 { f_802d02a4(n); }
                        else                         if v_pc >= 0x802D034C && v_pc <= 0x802D03B4 { f_802d034c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D0554 {
                        if v_pc >= 0x802D03E0 && v_pc <= 0x802D0424 { f_802d03e0(n); }
                        else                         if v_pc >= 0x802D0438 && v_pc <= 0x802D04C8 { f_802d0438(n); }
                        else                         if v_pc >= 0x802D04D8 && v_pc <= 0x802D0550 { f_802d04d8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D0554 && v_pc <= 0x802D05D0 { f_802d0554(n); }
                        else                         if v_pc >= 0x802D05D8 && v_pc <= 0x802D0668 { f_802d05d8(n); }
                        else                         if v_pc >= 0x802D067C && v_pc <= 0x802D0710 { f_802d067c(n); }
                        else                         if v_pc >= 0x802D0714 && v_pc <= 0x802D0758 { f_802d0714(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802D0B30 {
                    if v_pc < 0x802D0914 {
                        if v_pc >= 0x802D0784 && v_pc <= 0x802D0784 { f_802d0784(n); }
                        else                         if v_pc >= 0x802D07E0 && v_pc <= 0x802D0860 { f_802d07e0(n); }
                        else                         if v_pc >= 0x802D086C && v_pc <= 0x802D08EC { f_802d086c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D0914 && v_pc <= 0x802D09A4 { f_802d0914(n); }
                        else                         if v_pc >= 0x802D09B8 && v_pc <= 0x802D09F0 { f_802d09b8(n); }
                        else                         if v_pc >= 0x802D0A04 && v_pc <= 0x802D0A04 { f_802d0a04(n); }
                        else                         if v_pc >= 0x802D0A84 && v_pc <= 0x802D0B14 { f_802d0a84(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D0D10 {
                        if v_pc >= 0x802D0B30 && v_pc <= 0x802D0BD4 { f_802d0b30(n); }
                        else                         if v_pc >= 0x802D0BE0 && v_pc <= 0x802D0C68 { f_802d0be0(n); }
                        else                         if v_pc >= 0x802D0C6C && v_pc <= 0x802D0CFC { f_802d0c6c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D0D10 && v_pc <= 0x802D0D98 { f_802d0d10(n); }
                        else                         if v_pc >= 0x802D0DAC && v_pc <= 0x802D0E34 { f_802d0dac(n); }
                        else                         if v_pc >= 0x802D0E44 && v_pc <= 0x802D0ED0 { f_802d0e44(n); }
                        else                         if v_pc >= 0x802D0ED8 && v_pc <= 0x802D0F54 { f_802d0ed8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802D17C0 {
                if v_pc < 0x802D139C {
                    if v_pc < 0x802D1150 {
                        if v_pc >= 0x802D0F88 && v_pc <= 0x802D1018 { f_802d0f88(n); }
                        else                         if v_pc >= 0x802D1034 && v_pc <= 0x802D10A4 { f_802d1034(n); }
                        else                         if v_pc >= 0x802D10BC && v_pc <= 0x802D1148 { f_802d10bc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D1150 && v_pc <= 0x802D11F0 { f_802d1150(n); }
                        else                         if v_pc >= 0x802D1200 && v_pc <= 0x802D125C { f_802d1200(n); }
                        else                         if v_pc >= 0x802D1270 && v_pc <= 0x802D1300 { f_802d1270(n); }
                        else                         if v_pc >= 0x802D130C && v_pc <= 0x802D1398 { f_802d130c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D1544 {
                        if v_pc >= 0x802D139C && v_pc <= 0x802D141C { f_802d139c(n); }
                        else                         if v_pc >= 0x802D142C && v_pc <= 0x802D14B4 { f_802d142c(n); }
                        else                         if v_pc >= 0x802D14BC && v_pc <= 0x802D153C { f_802d14bc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D1544 && v_pc <= 0x802D15DC { f_802d1544(n); }
                        else                         if v_pc >= 0x802D15F0 && v_pc <= 0x802D1674 { f_802d15f0(n); }
                        else                         if v_pc >= 0x802D167C && v_pc <= 0x802D1708 { f_802d167c(n); }
                        else                         if v_pc >= 0x802D1724 && v_pc <= 0x802D17B0 { f_802d1724(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802D1BB8 {
                    if v_pc < 0x802D199C {
                        if v_pc >= 0x802D17C0 && v_pc <= 0x802D1838 { f_802d17c0(n); }
                        else                         if v_pc >= 0x802D1854 && v_pc <= 0x802D18F4 { f_802d1854(n); }
                        else                         if v_pc >= 0x802D1904 && v_pc <= 0x802D1988 { f_802d1904(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D199C && v_pc <= 0x802D1A2C { f_802d199c(n); }
                        else                         if v_pc >= 0x802D1A40 && v_pc <= 0x802D1AB0 { f_802d1a40(n); }
                        else                         if v_pc >= 0x802D1ABC && v_pc <= 0x802D1B30 { f_802d1abc(n); }
                        else                         if v_pc >= 0x802D1B38 && v_pc <= 0x802D1BA0 { f_802d1b38(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802D1DE4 {
                        if v_pc >= 0x802D1BB8 && v_pc <= 0x802D1C2C { f_802d1bb8(n); }
                        else                         if v_pc >= 0x802D1C34 && v_pc <= 0x802D1C94 { f_802d1c34(n); }
                        else                         if v_pc >= 0x802D1C9C && v_pc <= 0x802D1D20 { f_802d1c9c(n); }
                        else                         if v_pc >= 0x802D1D34 && v_pc <= 0x802D1DCC { f_802d1d34(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802D1DE4 && v_pc <= 0x802D1E80 { f_802d1de4(n); }
                        else                         if v_pc >= 0x802D1E8C && v_pc <= 0x802D1F34 { f_802d1e8c(n); }
                        else                         if v_pc >= 0x802D1F40 && v_pc <= 0x802D1FD8 { f_802d1f40(n); }
                        else                         if v_pc >= 0x802D1FE4 && v_pc <= 0x802D1FFC { f_802d1fe4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802D0044 || nxt > 0x802D1FFC { return; }
    }
}

pub fn f_802d0044(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0044 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D004Cu64;
                n.r[24] = 0xFu64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802D004C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D0054u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802D0054 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] != 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    cur_pc = 0x802D009C;
                } else {
                    cur_pc = 0x802D0064;
                }
            }
            0x802D0064 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), 0u64 as u8);
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802D0084u64;
                n.r[24] = 0xFu64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802D0084 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7424)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D00FC; return;
                } else {
                    cur_pc = 0x802D0094;
                }
            }
            0x802D0094 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0220; return;
                } else {
                    cur_pc = 0x802D009C;
                }
            }
            0x802D009C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D00A4u64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            0x802D00A4 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802D00B4u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A3D), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802D00B4 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D00C8; return;
                } else {
                    cur_pc = 0x802D00C4;
                }
            }
            0x802D00C4 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D00C8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d00c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D00C8 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D00D8;
                } else {
                    cur_pc = 0x802D00D4;
                }
            }
            0x802D00D4 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D00D8;
            }
            0x802D00D8 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802D00EC;
                } else {
                    cur_pc = 0x802D00E4;
                }
            }
            0x802D00E4 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D00EC;
            }
            0x802D00EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D01C4; return;
                } else {
                    cur_pc = 0x802D00F4;
                }
            }
            0x802D00F4 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (200i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D01C4; return;
                } else {
                    cur_pc = 0x802D0100;
                }
            }
            0x802D00FC => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802D0100;
            }
            0x802D0100 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A3D), 0u64 as u8);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x802D0134;
                } else {
                    cur_pc = 0x802D0118;
                }
            }
            0x802D0118 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC5BC)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFC5B8)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D014C; return;
                } else {
                    cur_pc = 0x802D0134;
                }
            }
            0x802D0134 => {
                cyc += 7;
                n.r[6] = 0xFFFFFFFF80400000u64;
                n.r[7] = 0xFFFFFFFF80400000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC5B8)) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xFFFFC5BC)) as i32 as i64 as u64;
                n.r[6] = n.r32(n.r[6] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D014C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d014c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D014C => {
                cyc += 10;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0174u64;
                n.r[8] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802A768C; return;
            }
            0x802D0174 => {
                cyc += 6;
                n.r[3] = 0x5u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A3C), n.r[3] as u8);
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) < 0;
                n.r[1] = if (n.r[2] as i64) < (50i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802D019C;
                } else {
                    cur_pc = 0x802D018C;
                }
            }
            0x802D018C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802D01AC;
                } else {
                    cur_pc = 0x802D0194;
                }
            }
            0x802D0194 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x32u64;
                if b_taken {
                    cur_pc = 0x802D01AC;
                } else {
                    cur_pc = 0x802D019C;
                }
            }
            0x802D019C => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (-49i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802D01AC;
                } else {
                    cur_pc = 0x802D01A8;
                }
            }
            0x802D01A8 => {
                cyc += 2;
                n.r[2] = 0xFFFFFFFFFFFFFFCEu64;
                cur_pc = 0x802D01AC;
            }
            0x802D01AC => {
                cyc += 4;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as i32) >> 1) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D01BCu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[2] as u16);
                n.cycles = cyc; n.pc = 0x802D05D8; return;
            }
            0x802D01BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0228; return;
                } else {
                    cur_pc = 0x802D01C4;
                }
            }
            0x802D01C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D01CCu64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802D01CC => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[31] = 0xFFFFFFFF802D01E0u64;
                n.fpu_lwc1(0, (n.r[1] as u32).wrapping_sub(0x2630));
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d01e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D01E0 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3A40), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802D01F4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            0x802D01F4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D01FCu64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802D01FC => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802D0218u64;
                n.r[24] = 0xFu64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802D0218 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0228; return;
                } else {
                    cur_pc = 0x802D0220;
                }
            }
            0x802D0220 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A3D), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802D0228; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0228(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0228 => {
                cyc += 31;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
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
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802D02A4u64;
                n.r[5] = 0xFu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d02a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D02A4 => {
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
            0x802D02F8 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = 0xFFFFFFFF802D0308u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D0438; return;
            }
            0x802D0308 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFC5C2)) as i32 as i64 as u64;
                n.r[23] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[23] == 0u64;
                if b_taken {
                    cur_pc = 0x802D0328;
                } else {
                    cur_pc = 0x802D031C;
                }
            }
            0x802D031C => {
                cyc += 3;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D040C; return;
                } else {
                    cur_pc = 0x802D0328;
                }
            }
            0x802D0328 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D040C; return;
                } else {
                    cur_pc = 0x802D0338;
                }
            }
            0x802D0338 => {
                cyc += 5;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFC5C2)) as i32 as i64 as u64;
                n.r[23] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D034Cu64;
                n.w8(n.r[22] as u32, n.r[23] as u8);
                n.cycles = cyc; n.pc = 0x802A5ED0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d034c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D034C => {
                cyc += 4;
                n.r[23] = n.r[8];
                n.r[1] = if (n.r[23] as i64) < (15i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D040C; return;
                } else {
                    cur_pc = 0x802D035C;
                }
            }
            0x802D035C => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x9810u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xFu64;
                n.r[12] = 0x1u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D0388u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802D0388 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x20000u64;
                n.r[9] = n.r[9] | 0x9810u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xFu64;
                n.r[12] = 0x2u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D03B4u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802D03B4 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x10000u64;
                n.r[9] = n.r[9] | 0xD4C0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xFu64;
                n.r[12] = 0x3u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D03E0u64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d03e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D03E0 => {
                cyc += 11;
                n.r[8] = 0xFFFFFFFF802C0000u64;
                n.r[9] = 0x10000u64;
                n.r[9] = n.r[9] | 0xD4C0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x2954)) as i32 as i64 as u64;
                n.r[7] = 0x1u64;
                n.r[10] = 0x1u64;
                n.r[11] = 0xFu64;
                n.r[12] = 0x4u64;
                n.r[13] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D040Cu64;
                n.r[21] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A6274; return;
            }
            0x802D040C => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D041C;
                } else {
                    cur_pc = 0x802D0418;
                }
            }
            0x802D0418 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D041C;
            }
            0x802D041C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D0424u64;
                n.r[21] = ((n.r[21] as u32) >> 5) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802C4584; return;
            }
            0x802D0424 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0438(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0438 => {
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
                cur_pc = 0x802D04B8;
            }
            0x802D04B8 => {
                cyc += 4;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[22] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[22] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0554; return;
                } else {
                    cur_pc = 0x802D04C8;
                }
            }
            0x802D04C8 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[22] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0554; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D04D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d04d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D04D8 => {
                cyc += 4;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x50)) as u64;
                n.r[1] = if (n.r[22] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0554; return;
                } else {
                    cur_pc = 0x802D04E8;
                }
            }
            0x802D04E8 => {
                cyc += 3;
                n.r[22] = n.r8((n.r[28] as u32).wrapping_add(0x9B)) as u64;
                let b_taken = n.r[22] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0554; return;
                } else {
                    cur_pc = 0x802D04F4;
                }
            }
            0x802D04F4 => {
                cyc += 3;
                n.r[5] = n.r32((n.r[28] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFFFFFE70u64;
                cur_pc = 0x802D04FC;
            }
            0x802D04FC => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x3A58)) as i32 as i64 as u64;
                n.r[7] = 0xFFFFFFFFFFFFFE70u64;
                n.r[4] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x3A50)) as i32 as i64 as u64;
                n.r[6] = 0xFAu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[7] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[8] as u32);
                n.r[8] = 0x3u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.r[8] = 0x32u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF802D0550u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8027BE7C; return;
            }
            0x802D0550 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D0554; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0554(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0554 => {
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
                cur_pc = 0x802D05D0;
            }
            0x802D05D0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d05d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D05D8 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5B4)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[8] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D061C;
                } else {
                    cur_pc = 0x802D0608;
                }
            }
            0x802D0608 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC5B8)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D062C;
                } else {
                    cur_pc = 0x802D061C;
                }
            }
            0x802D061C => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC5BC)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D062C;
            }
            0x802D062C => {
                cyc += 15;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[23] = 0xFFFFFFFF803F0000u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                n.r[21] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFD390)) as i32 as i64 as u64;
                n.w16((n.r[23] as u32).wrapping_add(0x2), n.r[10] as u16);
                n.r[31] = 0xFFFFFFFF802D0668u64;
                n.r[23] = 0x32C8u64;
                n.cycles = cyc; n.pc = 0x802AA764; return;
            }
            0x802D0668 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[2] = n.r8(n.r[2] as u32) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D068C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D067C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d067c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D067C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFC5B8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D0698;
                } else {
                    cur_pc = 0x802D068C;
                }
            }
            0x802D068C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFC5BC)) as i32 as i64 as u64;
                n.r[20] = n.r32(n.r[20] as u32) as i32 as i64 as u64;
                cur_pc = 0x802D0698;
            }
            0x802D0698 => {
                cyc += 18;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC5B4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D06E0u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C454; return;
            }
            0x802D06E0 => {
                cyc += 8;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC5B4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0700u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABBEC; return;
            }
            0x802D0700 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D0710 => {
                cyc += 2;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.cycles = cyc; n.pc = 0x802D0714; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0714(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0714 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.w64(n.r[29] as u32, n.r[31]);
                if b_taken {
                    cur_pc = 0x802D074C;
                } else {
                    cur_pc = 0x802D0724;
                }
            }
            0x802D0724 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                if b_taken {
                    cur_pc = 0x802D074C;
                } else {
                    cur_pc = 0x802D0734;
                }
            }
            0x802D0734 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] == n.r[1];
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    cur_pc = 0x802D074C;
                } else {
                    cur_pc = 0x802D0744;
                }
            }
            0x802D0744 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(2, (n.r[1] as u32).wrapping_sub(0x262C));
                if b_taken {
                    cur_pc = 0x802D0758;
                } else {
                    cur_pc = 0x802D074C;
                }
            }
            0x802D074C => {
                cyc += 4;
                n.r[1] = 0x41300000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                cur_pc = 0x802D0758;
            }
            0x802D0758 => {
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

pub fn f_802d0784(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0784 => {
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
                n.r[3] = 0x3Cu64;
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
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d07e0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D07E0 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC984)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC988)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC98C)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1400)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x1400)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC988)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC98C)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0x10u64;
                n.r[31] = 0xFFFFFFFF802D0860u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802D0860 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802D086Cu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC8D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d086c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D086C => {
                cyc += 33;
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x50u64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC97C)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC980)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[9] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[9] as u8);
                n.w8((n.r[28] as u32).wrapping_add(0xA2), n.r[9] as u8);
                n.r[9] = 0x1u64;
                cur_pc = 0x802D08EC;
            }
            0x802D08EC => {
                cyc += 10;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.w8((n.r[28] as u32).wrapping_add(0xA3), n.r[9] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFC97C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0914u64;
                n.r[24] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0914(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0914 => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC984)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFC988)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFC98C)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802D0950u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802D0950 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D0964u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D0964 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D0978u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D0978 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D098Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D098C => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D09A4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802D09A4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D09B8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d09b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D09B8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802D09CCu64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802D09CC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D09DCu64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802D09DC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D09F0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D09F0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802D0A04u64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0a04(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0A04 => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF9Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0xA0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3668), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802D0A84; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0a84(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0A84 => {
                cyc += 14;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3666), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3667), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC984)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0x10u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0ABCu64;
                n.r[11] = 0x2134u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802D0ABC => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0x10u64;
                n.r[5] = 0x64u64;
                n.r[6] = 0x2Du64;
                n.r[31] = 0xFFFFFFFF802D0AD4u64;
                n.r[7] = 0x2Du64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802D0AD4 => {
                cyc += 8;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D0AF4u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D0AF4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D0B08u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D0B08 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D0B14u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802D0F98; return;
            }
            0x802D0B14 => {
                cyc += 7;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3674)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x3678)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0B30u64;
                n.r[6] = 0x1400u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0b30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0B30 => {
                cyc += 13;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC984)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC98C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC988)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0B64u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            0x802D0B64 => {
                cyc += 11;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.w32((n.r[1] as u32).wrapping_add(0x7844), 0u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D0B90 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC8D0)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0BE4; return;
                } else {
                    cur_pc = 0x802D0BB4;
                }
            }
            0x802D0BB4 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0BE4; return;
                } else {
                    cur_pc = 0x802D0BC4;
                }
            }
            0x802D0BC4 => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0BE4; return;
                } else {
                    cur_pc = 0x802D0BD4;
                }
            }
            0x802D0BD4 => {
                cyc += 3;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D0BE4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D0BE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0be0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0BE0 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802D0BE4;
            }
            0x802D0BE4 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D0BF8 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC8D0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3678)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x3674)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0C2Cu64;
                n.r[6] = 0x1400u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802D0C2C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0C3Cu64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D0C3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D0C44u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802D0C44 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802D0C50u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3670)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802608C8; return;
            }
            0x802D0C50 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D0C68 => {
                cyc += 2;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.cycles = cyc; n.pc = 0x802D0C6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0c6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0C6C => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC8D0)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0x7D0u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFFFFFC18u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802D0CA4;
            }
            0x802D0CA4 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x50u64;
                n.r[31] = 0xFFFFFFFF802D0CB8u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC990)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802D0CB8 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x22D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0CCCu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A05D0; return;
            }
            0x802D0CCC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x22D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0CDCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A05F8; return;
            }
            0x802D0CDC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x22D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0CECu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0620; return;
            }
            0x802D0CEC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF802C0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x22D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0CFCu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0508; return;
            }
            0x802D0CFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802D0D10u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0d10(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0D10 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802D0D24u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D0D24 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802D0D40u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802D0D40 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802D0D54u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D0D54 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802D0D68u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D0D68 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802D0D84u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802D0D84 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802D0D98u64;
                n.r[3] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D0D98 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802D0DACu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0dac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0DAC => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802D0DC8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802D0DC8 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D0DE4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802D0DE4 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802D0E00u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802D0E00 => {
                cyc += 7;
                n.r[1] = 0x3F000000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802D0E1Cu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802D0E1C => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802D0E34u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802D0E34 => {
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

pub fn f_802d0e44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0E44 => {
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
                cur_pc = 0x802D0E74;
            }
            0x802D0E74 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC8D0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[16] = 0xFFFFFFFF80400000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFC980)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFC97C)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                cur_pc = 0x802D0EC4;
            }
            0x802D0EC4 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0ED0u64;
                n.r[24] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802D0ED0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D0ED8u64;
                n.cycles = cyc; n.pc = 0x802D22F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0ed8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0ED8 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC97C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC980)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0F04u64;
                n.r[5] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802D0F04 => {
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
            0x802D0F54 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC97C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC980)) as i32 as i64 as u64;
                n.r[7] = 0x10u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0F88u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d0f88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D0F88 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802D0F98 => {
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
                cur_pc = 0x802D0FC8;
            }
            0x802D0FC8 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D0FF4u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC8D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D0F54; return;
            }
            0x802D0FF4 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802D1008;
                } else {
                    cur_pc = 0x802D1000;
                }
            }
            0x802D1000 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D1008u64;
                n.cycles = cyc; n.pc = 0x802D1360; return;
            }
            0x802D1008 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D1010u64;
                n.cycles = cyc; n.pc = 0x802D249C; return;
            }
            0x802D1010 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D1018u64;
                n.cycles = cyc; n.pc = 0x802D2444; return;
            }
            0x802D1018 => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0xCu64;
                n.r[31] = 0xFFFFFFFF802D1034u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1034(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1034 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D103Cu64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802D103C => {
                cyc += 3;
                n.r[9] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x802D1050;
                } else {
                    cur_pc = 0x802D1048;
                }
            }
            0x802D1048 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D1050u64;
                n.cycles = cyc; n.pc = 0x802A77D0; return;
            }
            0x802D1050 => {
                cyc += 6;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x59D8u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1068u64;
                n.r[23] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802D1068 => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1074u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802D1074 => {
                cyc += 5;
                n.r[1] = 0x42F00000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1088u64;
                n.r[15] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802D1088 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x3668)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802D10A4;
                } else {
                    cur_pc = 0x802D1098;
                }
            }
            0x802D1098 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802D10A4u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC994)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802D10A4 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFC980)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D10BCu64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d10bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D10BC => {
                cyc += 13;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFC97C)) as i32 as i64 as u64;
                n.r[25] = 0x78u64;
                n.r[30] = 0x78u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802D10F0u64;
                n.r[24] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802D10F0 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC988)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC98C)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802D1134;
                } else {
                    cur_pc = 0x802D1118;
                }
            }
            0x802D1118 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802D112Cu64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802D112C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D1148;
                } else {
                    cur_pc = 0x802D1134;
                }
            }
            0x802D1134 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802D1148u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802D1148 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D1150u64;
                n.cycles = cyc; n.pc = 0x802D22F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1150(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1150 => {
                cyc += 17;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC97C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC980)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x6470)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x0u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1194u64;
                n.r[24] = 0x10u64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            0x802D1194 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D119Cu64;
                n.r[24] = 0x10u64;
                n.cycles = cyc; n.pc = 0x8029C52C; return;
            }
            0x802D119C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D11A4u64;
                n.cycles = cyc; n.pc = 0x8029AA10; return;
            }
            0x802D11A4 => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x77D0)) as i32 as i64 as u64;
                n.w32(n.r[5] as u32, n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF802D11C0u64;
                n.r[24] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802BE77C; return;
            }
            0x802D11C0 => {
                cyc += 4;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_add(0x7425)) as u64;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1280; return;
                } else {
                    cur_pc = 0x802D11D0;
                }
            }
            0x802D11D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D11D8u64;
                n.cycles = cyc; n.pc = 0x8029A914; return;
            }
            0x802D11D8 => {
                cyc += 6;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3668), n.r[2] as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802D11F0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3666), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802D11F0 => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFF800)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1204; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1200; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1200(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1200 => {
                cyc += 2;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                cur_pc = 0x802D1204;
            }
            0x802D1204 => {
                cyc += 3;
                n.r[3] = ((n.r[3] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[3] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D1214;
                } else {
                    cur_pc = 0x802D1210;
                }
            }
            0x802D1210 => {
                cyc += 2;
                n.r[3] = (0u32.wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D1214;
            }
            0x802D1214 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802D1228;
                } else {
                    cur_pc = 0x802D1220;
                }
            }
            0x802D1220 => {
                cyc += 3;
                n.r[4] = 0xFFFu64;
                n.r[3] = ((n.r[4] as u32).wrapping_sub(n.r[3] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D1228;
            }
            0x802D1228 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (400i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802D1240;
                } else {
                    cur_pc = 0x802D1234;
                }
            }
            0x802D1234 => {
                cyc += 4;
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3666), n.r[3] as u8);
                cur_pc = 0x802D1240;
            }
            0x802D1240 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D1248u64;
                n.cycles = cyc; n.pc = 0x802A70D8; return;
            }
            0x802D1248 => {
                cyc += 5;
                n.r[1] = 0x3E800000u64;
                n.fpu_mtc1(0, n.r[1] as u32);
                n.r[4] = n.r16((n.r[28] as u32).wrapping_add(0x4E)) as u64;
                n.r[31] = 0xFFFFFFFF802D125Cu64;
                n.r[5] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.cycles = cyc; n.pc = 0x802A71DC; return;
            }
            0x802D125C => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x366C), n.r[4] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[4] as u16);
                n.r[31] = 0xFFFFFFFF802D1270u64;
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[4] as u16);
                n.cycles = cyc; n.pc = 0x802A746C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1270(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1270 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D1278u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A6FE4; return;
            }
            0x802D1278 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D1290;
                } else {
                    cur_pc = 0x802D1280;
                }
            }
            0x802D1280 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3668), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3666), 0u64 as u8);
                cur_pc = 0x802D1290;
            }
            0x802D1290 => {
                cyc += 29;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC978)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[2] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC97C)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC980)) as i32 as i64 as u64;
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
                cur_pc = 0x802D1300;
            }
            0x802D1300 => {
                cyc += 3;
                n.w16((n.r[1] as u32).wrapping_add(0x4440), n.r[5] as u16);
                n.r[31] = 0xFFFFFFFF802D130Cu64;
                n.r[5] = 0x10u64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d130c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D130C => {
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
            0x802D1360 => {
                cyc += 2;
                n.r[21] = n.r8((n.r[28] as u32).wrapping_add(0xA1)) as u64;
                cur_pc = 0x802D1364;
            }
            0x802D1364 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[21] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D139C; return;
                } else {
                    cur_pc = 0x802D1374;
                }
            }
            0x802D1370 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF80)) as i32 as i64 as u64;
                cur_pc = 0x802D1374;
            }
            0x802D1374 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[21] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1DBC; return;
                } else {
                    cur_pc = 0x802D1380;
                }
            }
            0x802D1380 => {
                cyc += 2;
                let b_taken = n.r[21] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1FE4; return;
                } else {
                    cur_pc = 0x802D1388;
                }
            }
            0x802D1388 => {
                cyc += 2;
                let b_taken = n.r[21] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D21A4; return;
                } else {
                    cur_pc = 0x802D1390;
                }
            }
            0x802D1390 => {
                cyc += 2;
                let b_taken = n.r[21] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2258; return;
                } else {
                    cur_pc = 0x802D1398;
                }
            }
            0x802D1398 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802D1398); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d139c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D139C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D13ACu64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D13AC => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    cur_pc = 0x802D13F0;
                } else {
                    cur_pc = 0x802D13B8;
                }
            }
            0x802D13B8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D13C8u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D13C8 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    cur_pc = 0x802D13F0;
                } else {
                    cur_pc = 0x802D13D4;
                }
            }
            0x802D13D4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D13E4u64;
                n.r[2] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D13E4 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D142C; return;
                } else {
                    cur_pc = 0x802D13F0;
                }
            }
            0x802D13F0 => {
                cyc += 6;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_sub(0x366A)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x366A), n.r[9] as u16);
                let b_taken = n.r[9] == n.r[5];
                n.r[1] = 0x6u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D142C; return;
                } else {
                    cur_pc = 0x802D1408;
                }
            }
            0x802D1408 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                n.r[5] = 0x4Eu64;
                if b_taken {
                    cur_pc = 0x802D141C;
                } else {
                    cur_pc = 0x802D1410;
                }
            }
            0x802D1410 => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[9] != n.r[1];
                n.r[5] = 0x4Fu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D142C; return;
                } else {
                    cur_pc = 0x802D141C;
                }
            }
            0x802D141C => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D142Cu64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d142c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D142C => {
                cyc += 3;
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1740; return;
                } else {
                    cur_pc = 0x802D1438;
                }
            }
            0x802D1438 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA3)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D15F0; return;
                } else {
                    cur_pc = 0x802D1444;
                }
            }
            0x802D1444 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1460u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D1460 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1470u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D1470 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802D14A4;
                } else {
                    cur_pc = 0x802D1478;
                }
            }
            0x802D1478 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1488u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D1488 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D149Cu64;
                n.r[3] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D149C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D15A0; return;
                } else {
                    cur_pc = 0x802D14A4;
                }
            }
            0x802D14A4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D14B4u64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D14B4 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D14E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D14BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d14bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D14BC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D14CCu64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D14CC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D14E0u64;
                n.r[3] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D14E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D15A0; return;
                } else {
                    cur_pc = 0x802D14E8;
                }
            }
            0x802D14E8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D14F8u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D14F8 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802D152C;
                } else {
                    cur_pc = 0x802D1500;
                }
            }
            0x802D1500 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1510u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D1510 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802D1524u64;
                n.r[3] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D1524 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D15A0; return;
                } else {
                    cur_pc = 0x802D152C;
                }
            }
            0x802D152C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D153Cu64;
                n.r[2] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D153C => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1570; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1544; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1544(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1544 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1554u64;
                n.r[2] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D1554 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802D1568u64;
                n.r[3] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D1568 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D15A0;
                } else {
                    cur_pc = 0x802D1570;
                }
            }
            0x802D1570 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D158Cu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D158C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D15A0u64;
                n.r[3] = 0x7u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D15A0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D15B4u64;
                n.r[3] = 0x1Eu64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D15B4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D15C8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D15C8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D15DCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D15DC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D15F0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d15f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D15F0 => {
                cyc += 6;
                n.r[2] = 0x0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA3), n.r[2] as u8);
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1608u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D1608 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D1614;
                }
            }
            0x802D1614 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1624u64;
                n.r[2] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D1624 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D1630;
                }
            }
            0x802D1630 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1640u64;
                n.r[2] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D1640 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D164C;
                }
            }
            0x802D164C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D165Cu64;
                n.r[2] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D165C => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D1668;
                }
            }
            0x802D1668 => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1674u64;
                n.r[5] = 0x1Eu64;
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            0x802D1674 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D167C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d167c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D167C => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1688u64;
                n.r[5] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8026A8E0; return;
            }
            0x802D1688 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802D1708;
                } else {
                    cur_pc = 0x802D1690;
                }
            }
            0x802D1690 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x802D16D0;
                } else {
                    cur_pc = 0x802D1698;
                }
            }
            0x802D1698 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D16B4u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D16B4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802D16C8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D16C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D16D0;
                }
            }
            0x802D16D0 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D16ECu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D16EC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802D1700u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1700 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D1708;
                }
            }
            0x802D1708 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1724u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1724(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1724 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802D1738u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1738 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D1740;
                }
            }
            0x802D1740 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA3)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D18B8; return;
                } else {
                    cur_pc = 0x802D1750;
                }
            }
            0x802D1750 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D176Cu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D176C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D177Cu64;
                n.r[2] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D177C => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802D17B0;
                } else {
                    cur_pc = 0x802D1784;
                }
            }
            0x802D1784 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802D1798u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D1798 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D17A8u64;
                n.r[2] = 0x7u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D17A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1868; return;
                } else {
                    cur_pc = 0x802D17B0;
                }
            }
            0x802D17B0 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D17C0u64;
                n.r[2] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d17c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D17C0 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802D17F4;
                } else {
                    cur_pc = 0x802D17C8;
                }
            }
            0x802D17C8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x8u64;
                n.r[31] = 0xFFFFFFFF802D17DCu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D17DC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D17ECu64;
                n.r[2] = 0x8u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D17EC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1868; return;
                } else {
                    cur_pc = 0x802D17F4;
                }
            }
            0x802D17F4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1804u64;
                n.r[2] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D1804 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802D1838;
                } else {
                    cur_pc = 0x802D180C;
                }
            }
            0x802D180C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x9u64;
                n.r[31] = 0xFFFFFFFF802D1820u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D1820 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1830u64;
                n.r[2] = 0x9u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D1830 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1868; return;
                } else {
                    cur_pc = 0x802D1838;
                }
            }
            0x802D1838 => {
                cyc += 7;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1854u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1854(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1854 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x7u64;
                n.r[31] = 0xFFFFFFFF802D1868u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D1868 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D187Cu64;
                n.r[3] = 0x28u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D187C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1890u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1890 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D18A4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D18A4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D18B8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D18B8 => {
                cyc += 6;
                n.r[2] = 0x1u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA3), n.r[2] as u8);
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D18D0u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D18D0 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D18DC;
                }
            }
            0x802D18DC => {
                cyc += 6;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC35)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), 0u64 as u8);
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1914; return;
                } else {
                    cur_pc = 0x802D18F4;
                }
            }
            0x802D18F4 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC1C)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1934; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1904; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1904(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1904 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC1D)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802D1934;
                } else {
                    cur_pc = 0x802D1914;
                }
            }
            0x802D1914 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC1A)) as u64;
                let b_taken = n.r[21] != 0u64;
                if b_taken {
                    cur_pc = 0x802D1934;
                } else {
                    cur_pc = 0x802D1924;
                }
            }
            0x802D1924 => {
                cyc += 4;
                n.r[21] = 0xFFFFFFFF80370000u64;
                n.r[21] = n.r8((n.r[21] as u32).wrapping_add(0xC1B)) as u64;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1A78; return;
                } else {
                    cur_pc = 0x802D1934;
                }
            }
            0x802D1934 => {
                cyc += 4;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[1] = if (n.r[21] as i64) < (150i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1A78; return;
                } else {
                    cur_pc = 0x802D1944;
                }
            }
            0x802D1944 => {
                cyc += 9;
                n.fpu_mtc1(2, 0u32);
                n.r[21] = 0x1u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1968u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D1968 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA2)) as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802D1988;
                } else {
                    cur_pc = 0x802D1974;
                }
            }
            0x802D1974 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D19B4; return;
                } else {
                    cur_pc = 0x802D197C;
                }
            }
            0x802D197C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D19E0; return;
                } else {
                    cur_pc = 0x802D1984;
                }
            }
            0x802D1984 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802D1984); return;
            }
            0x802D1988 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D199Cu64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d199c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D199C => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D19ACu64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D19AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D1A04;
                } else {
                    cur_pc = 0x802D19B4;
                }
            }
            0x802D19B4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802D19C8u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D19C8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D19D8u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D19D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D1A04;
                } else {
                    cur_pc = 0x802D19E0;
                }
            }
            0x802D19E0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802D19F4u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D19F4 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1A04u64;
                n.r[2] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A02E4; return;
            }
            0x802D1A04 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1A18u64;
                n.r[3] = 0x50u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D1A18 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1A2Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1A2C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1A40u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1a40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1A40 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1A54u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1A54 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(12, (n.r[1] as u32).wrapping_sub(0x2620));
                n.r[4] = 0x6u64;
                n.r[6] = 0x64u64;
                n.r[5] = n.fpu_mfc1(12);
                n.r[31] = 0xFFFFFFFF802D1A70u64;
                n.cycles = cyc; n.pc = 0x80278EB0; return;
            }
            0x802D1A70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D1A78;
                }
            }
            0x802D1A78 => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0xA2)) as u64;
                let b_taken = n.r[2] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802D1A98;
                } else {
                    cur_pc = 0x802D1A84;
                }
            }
            0x802D1A84 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1B38; return;
                } else {
                    cur_pc = 0x802D1A8C;
                }
            }
            0x802D1A8C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1BD8; return;
                } else {
                    cur_pc = 0x802D1A94;
                }
            }
            0x802D1A94 => {
                cyc += 1;
                n.cycles = cyc; n.on_syscall(0x802D1A94); return;
            }
            0x802D1A98 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1AA8u64;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D1AA8 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1C78; return;
                } else {
                    cur_pc = 0x802D1AB0;
                }
            }
            0x802D1AB0 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1AD8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1ABC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1abc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1ABC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D1AD0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1AD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D1AEC;
                } else {
                    cur_pc = 0x802D1AD8;
                }
            }
            0x802D1AD8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D1AECu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1AEC => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D1AF8;
                } else {
                    cur_pc = 0x802D1AF4;
                }
            }
            0x802D1AF4 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D1AF8;
            }
            0x802D1AF8 => {
                cyc += 2;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    cur_pc = 0x802D1B1C;
                } else {
                    cur_pc = 0x802D1B00;
                }
            }
            0x802D1B00 => {
                cyc += 6;
                n.r[3] = 0x18u64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802D1B1C;
                } else {
                    cur_pc = 0x802D1B18;
                }
            }
            0x802D1B18 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D1B18); return;
            }
            0x802D1B1C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D1B30u64;
                n.r[3] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D1B30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1B38; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1b38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1B38 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1B48u64;
                n.r[2] = 0x5u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D1B48 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1C78; return;
                } else {
                    cur_pc = 0x802D1B50;
                }
            }
            0x802D1B50 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D1B78;
                } else {
                    cur_pc = 0x802D1B5C;
                }
            }
            0x802D1B5C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802D1B70u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1B70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D1B8C;
                } else {
                    cur_pc = 0x802D1B78;
                }
            }
            0x802D1B78 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802D1B8Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1B8C => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D1B98;
                } else {
                    cur_pc = 0x802D1B94;
                }
            }
            0x802D1B94 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D1B98;
            }
            0x802D1B98 => {
                cyc += 2;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1BBC; return;
                } else {
                    cur_pc = 0x802D1BA0;
                }
            }
            0x802D1BA0 => {
                cyc += 6;
                n.r[3] = 0x18u64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1BBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1BB8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1bb8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1BB8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D1BB8); return;
            }
            0x802D1BBC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802D1BD0u64;
                n.r[3] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D1BD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D1BD8;
                }
            }
            0x802D1BD8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1BE8u64;
                n.r[2] = 0x6u64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D1BE8 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1C78; return;
                } else {
                    cur_pc = 0x802D1BF0;
                }
            }
            0x802D1BF0 => {
                cyc += 3;
                n.r[21] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D1C18;
                } else {
                    cur_pc = 0x802D1BFC;
                }
            }
            0x802D1BFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802D1C10u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1C10 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D1C2C;
                } else {
                    cur_pc = 0x802D1C18;
                }
            }
            0x802D1C18 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802D1C2Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1C2C => {
                cyc += 2;
                let b_taken = (n.r[21] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1C38; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1C34; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1c34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1C34 => {
                cyc += 2;
                n.r[21] = (0u32.wrapping_sub(n.r[21] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D1C38;
            }
            0x802D1C38 => {
                cyc += 2;
                let b_taken = n.r[21] == 0u64;
                if b_taken {
                    cur_pc = 0x802D1C5C;
                } else {
                    cur_pc = 0x802D1C40;
                }
            }
            0x802D1C40 => {
                cyc += 6;
                n.r[3] = 0x18u64;
                n.divu(n.r[21] as u32, n.r[3] as u32);
                n.r[21] = n.lo;
                n.r[21] = n.lo;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    cur_pc = 0x802D1C5C;
                } else {
                    cur_pc = 0x802D1C58;
                }
            }
            0x802D1C58 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802D1C58); return;
            }
            0x802D1C5C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802D1C70u64;
                n.r[3] = n.r[21];
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D1C70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D1C78;
                }
            }
            0x802D1C78 => {
                cyc += 3;
                n.r[2] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[2] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802D1C88;
                } else {
                    cur_pc = 0x802D1C84;
                }
            }
            0x802D1C84 => {
                cyc += 2;
                n.r[2] = (0u32.wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802D1C88;
            }
            0x802D1C88 => {
                cyc += 3;
                n.r[1] = if (n.r[2] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[2] as i64) < (110i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1D5C; return;
                } else {
                    cur_pc = 0x802D1C94;
                }
            }
            0x802D1C94 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1CFC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1C9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1c9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1C9C => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802D1CC0;
                } else {
                    cur_pc = 0x802D1CA4;
                }
            }
            0x802D1CA4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802D1CB8u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1CB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D1CD4;
                } else {
                    cur_pc = 0x802D1CC0;
                }
            }
            0x802D1CC0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[31] = 0xFFFFFFFF802D1CD4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1CD4 => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x6u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1CF0u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D1CF0 => {
                cyc += 3;
                n.r[2] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA2), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1BD8; return;
                } else {
                    cur_pc = 0x802D1CFC;
                }
            }
            0x802D1CFC => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802D1D20;
                } else {
                    cur_pc = 0x802D1D04;
                }
            }
            0x802D1D04 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802D1D18u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1D18 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1D34; return;
                } else {
                    cur_pc = 0x802D1D20;
                }
            }
            0x802D1D20 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[31] = 0xFFFFFFFF802D1D34u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1d34(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1D34 => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x5u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1D50u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D1D50 => {
                cyc += 3;
                n.r[2] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA2), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1B38; return;
                } else {
                    cur_pc = 0x802D1D5C;
                }
            }
            0x802D1D5C => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802D1D80;
                } else {
                    cur_pc = 0x802D1D64;
                }
            }
            0x802D1D64 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D1D78u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1D78 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802D1D94;
                } else {
                    cur_pc = 0x802D1D80;
                }
            }
            0x802D1D80 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802D1D94u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1D94 => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1DB0u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D1DB0 => {
                cyc += 3;
                n.r[2] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA2), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1A98; return;
                } else {
                    cur_pc = 0x802D1DBC;
                }
            }
            0x802D1DBC => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7844)) as i32 as i64 as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1DE4; return;
                } else {
                    cur_pc = 0x802D1DCC;
                }
            }
            0x802D1DCC => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x51u64;
                n.r[31] = 0xFFFFFFFF802D1DE4u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x7844)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1de4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1DE4 => {
                cyc += 3;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x9C)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1E8C; return;
                } else {
                    cur_pc = 0x802D1DF0;
                }
            }
            0x802D1DF0 => {
                cyc += 3;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x9D)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1F34; return;
                } else {
                    cur_pc = 0x802D1DFC;
                }
            }
            0x802D1DFC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_sub(0x3666)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1F34; return;
                } else {
                    cur_pc = 0x802D1E0C;
                }
            }
            0x802D1E0C => {
                cyc += 6;
                n.r[21] = 0x118u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[21] as u16);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1E24u64;
                n.r[2] = 0x1Fu64;
                n.cycles = cyc; n.pc = 0x802A04BC; return;
            }
            0x802D1E24 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[3] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D1E30;
                }
            }
            0x802D1E30 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802D1E44u64;
                n.r[3] = 0xAu64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D1E44 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802D1E58u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1E58 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802D1E6Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D1E6C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802D1E80u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1E80 => {
                cyc += 3;
                n.r[21] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1E8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1e8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1E8C => {
                cyc += 4;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[3] = ((n.r[3] as i32) >> 1) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802D1E9Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                n.cycles = cyc; n.pc = 0x802794A4; return;
            }
            0x802D1E9C => {
                cyc += 9;
                n.fpu_mtc1(2, 0u32);
                n.r[21] = 0x3u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x3u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1EC0u64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D1EC0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1ED4u64;
                n.r[3] = 0x3u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D1ED4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1EE8u64;
                n.r[3] = 0x21u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D1EE8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1EFCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1EFC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1F10u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D1F10 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1F24u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1F24 => {
                cyc += 4;
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7804), n.r[3] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    cur_pc = 0x802D1F34;
                }
            }
            0x802D1F34 => {
                cyc += 3;
                n.r[3] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                let b_taken = (n.r[3] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D1F48; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1F40; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1f40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1F40 => {
                cyc += 3;
                n.r[3] = 0x3Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x76), n.r[3] as u16);
                cur_pc = 0x802D1F48;
            }
            0x802D1F48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D1F50u64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802D1F50 => {
                cyc += 7;
                n.fpu_mtc1(2, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D1F6Cu64;
                n.fpu_s(6, 0, 2, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802D1F6C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1F80u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8029F9D4; return;
            }
            0x802D1F80 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1F94u64;
                n.r[3] = 0x32u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802D1F94 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1FA8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802D1FA8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1FBCu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802D1FBC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5D0)) as i32 as i64 as u64;
                n.r[2] = 0x1Fu64;
                n.r[31] = 0xFFFFFFFF802D1FD0u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802D1FD0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802D1FD8u64;
                n.cycles = cyc; n.pc = 0x802794A4; return;
            }
            0x802D1FD8 => {
                cyc += 3;
                n.r[21] = 0x0u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[28] as u32).wrapping_add(0xA1), n.r[21] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D22E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D1FE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802d1fe4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802D1FE4 => {
                cyc += 3;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x9C)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D20F0; return;
                } else {
                    cur_pc = 0x802D1FF0;
                }
            }
            0x802D1FF0 => {
                cyc += 3;
                n.r[3] = n.r8((n.r[28] as u32).wrapping_add(0x9D)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2030; return;
                } else {
                    cur_pc = 0x802D1FFC;
                }
            }
            0x802D1FFC => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_sub(0x3666)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802D2030; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802D200C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

