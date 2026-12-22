// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x801F106C {
            if v_pc < 0x801F08B0 {
                if v_pc < 0x801F044C {
                    if v_pc < 0x801F024C {
                        if v_pc >= 0x801F0010 && v_pc <= 0x801F0090 { f_801f0010(n); }
                        else                         if v_pc >= 0x801F0094 && v_pc <= 0x801F0110 { f_801f0094(n); }
                        else                         if v_pc >= 0x801F0114 && v_pc <= 0x801F0164 { f_801f0114(n); }
                        else                         if v_pc >= 0x801F01C0 && v_pc <= 0x801F0248 { f_801f01c0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F024C && v_pc <= 0x801F02C8 { f_801f024c(n); }
                        else                         if v_pc >= 0x801F02CC && v_pc <= 0x801F0348 { f_801f02cc(n); }
                        else                         if v_pc >= 0x801F034C && v_pc <= 0x801F03B8 { f_801f034c(n); }
                        else                         if v_pc >= 0x801F03CC && v_pc <= 0x801F03CC { f_801f03cc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F06AC {
                        if v_pc >= 0x801F044C && v_pc <= 0x801F04CC { f_801f044c(n); }
                        else                         if v_pc >= 0x801F04F0 && v_pc <= 0x801F0570 { f_801f04f0(n); }
                        else                         if v_pc >= 0x801F0598 && v_pc <= 0x801F05F0 { f_801f0598(n); }
                        else                         if v_pc >= 0x801F0618 && v_pc <= 0x801F0698 { f_801f0618(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F06AC && v_pc <= 0x801F072C { f_801f06ac(n); }
                        else                         if v_pc >= 0x801F0730 && v_pc <= 0x801F07AC { f_801f0730(n); }
                        else                         if v_pc >= 0x801F07B0 && v_pc <= 0x801F082C { f_801f07b0(n); }
                        else                         if v_pc >= 0x801F0830 && v_pc <= 0x801F08AC { f_801f0830(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801F0C6C {
                    if v_pc < 0x801F0A68 {
                        if v_pc >= 0x801F08B0 && v_pc <= 0x801F08DC { f_801f08b0(n); }
                        else                         if v_pc >= 0x801F08E8 && v_pc <= 0x801F095C { f_801f08e8(n); }
                        else                         if v_pc >= 0x801F0968 && v_pc <= 0x801F09DC { f_801f0968(n); }
                        else                         if v_pc >= 0x801F09E8 && v_pc <= 0x801F0A5C { f_801f09e8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F0A68 && v_pc <= 0x801F0ADC { f_801f0a68(n); }
                        else                         if v_pc >= 0x801F0AE8 && v_pc <= 0x801F0B60 { f_801f0ae8(n); }
                        else                         if v_pc >= 0x801F0B6C && v_pc <= 0x801F0BE0 { f_801f0b6c(n); }
                        else                         if v_pc >= 0x801F0BEC && v_pc <= 0x801F0C60 { f_801f0bec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F0E68 {
                        if v_pc >= 0x801F0C6C && v_pc <= 0x801F0CE0 { f_801f0c6c(n); }
                        else                         if v_pc >= 0x801F0CEC && v_pc <= 0x801F0D60 { f_801f0cec(n); }
                        else                         if v_pc >= 0x801F0D6C && v_pc <= 0x801F0DDC { f_801f0d6c(n); }
                        else                         if v_pc >= 0x801F0DE8 && v_pc <= 0x801F0E5C { f_801f0de8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F0E68 && v_pc <= 0x801F0EDC { f_801f0e68(n); }
                        else                         if v_pc >= 0x801F0EE8 && v_pc <= 0x801F0F5C { f_801f0ee8(n); }
                        else                         if v_pc >= 0x801F0F68 && v_pc <= 0x801F0FDC { f_801f0f68(n); }
                        else                         if v_pc >= 0x801F0FE8 && v_pc <= 0x801F1060 { f_801f0fe8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x801F186C {
                if v_pc < 0x801F1468 {
                    if v_pc < 0x801F126C {
                        if v_pc >= 0x801F106C && v_pc <= 0x801F10E0 { f_801f106c(n); }
                        else                         if v_pc >= 0x801F10EC && v_pc <= 0x801F1160 { f_801f10ec(n); }
                        else                         if v_pc >= 0x801F116C && v_pc <= 0x801F11E0 { f_801f116c(n); }
                        else                         if v_pc >= 0x801F11EC && v_pc <= 0x801F1260 { f_801f11ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F126C && v_pc <= 0x801F12DC { f_801f126c(n); }
                        else                         if v_pc >= 0x801F12E8 && v_pc <= 0x801F135C { f_801f12e8(n); }
                        else                         if v_pc >= 0x801F1368 && v_pc <= 0x801F13DC { f_801f1368(n); }
                        else                         if v_pc >= 0x801F13E8 && v_pc <= 0x801F145C { f_801f13e8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F165C {
                        if v_pc >= 0x801F1468 && v_pc <= 0x801F14DC { f_801f1468(n); }
                        else                         if v_pc >= 0x801F14E8 && v_pc <= 0x801F1560 { f_801f14e8(n); }
                        else                         if v_pc >= 0x801F1568 && v_pc <= 0x801F15B4 { f_801f1568(n); }
                        else                         if v_pc >= 0x801F15DC && v_pc <= 0x801F1624 { f_801f15dc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F165C && v_pc <= 0x801F16DC { f_801f165c(n); }
                        else                         if v_pc >= 0x801F16E4 && v_pc <= 0x801F1764 { f_801f16e4(n); }
                        else                         if v_pc >= 0x801F176C && v_pc <= 0x801F17E4 { f_801f176c(n); }
                        else                         if v_pc >= 0x801F17EC && v_pc <= 0x801F1864 { f_801f17ec(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x801F1C1C {
                    if v_pc < 0x801F1AA0 {
                        if v_pc >= 0x801F186C && v_pc <= 0x801F18E4 { f_801f186c(n); }
                        else                         if v_pc >= 0x801F18EC && v_pc <= 0x801F1964 { f_801f18ec(n); }
                        else                         if v_pc >= 0x801F196C && v_pc <= 0x801F19F0 { f_801f196c(n); }
                        else                         if v_pc >= 0x801F1A00 && v_pc <= 0x801F1A20 { f_801f1a00(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F1AA0 && v_pc <= 0x801F1AA0 { f_801f1aa0(n); }
                        else                         if v_pc >= 0x801F1AD4 && v_pc <= 0x801F1AD4 { f_801f1ad4(n); }
                        else                         if v_pc >= 0x801F1B54 && v_pc <= 0x801F1B8C { f_801f1b54(n); }
                        else                         if v_pc >= 0x801F1B9C && v_pc <= 0x801F1B9C { f_801f1b9c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x801F1DEC {
                        if v_pc >= 0x801F1C1C && v_pc <= 0x801F1C1C { f_801f1c1c(n); }
                        else                         if v_pc >= 0x801F1C50 && v_pc <= 0x801F1C50 { f_801f1c50(n); }
                        else                         if v_pc >= 0x801F1CD0 && v_pc <= 0x801F1D38 { f_801f1cd0(n); }
                        else                         if v_pc >= 0x801F1D4C && v_pc <= 0x801F1DE4 { f_801f1d4c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x801F1DEC && v_pc <= 0x801F1E5C { f_801f1dec(n); }
                        else                         if v_pc >= 0x801F1E88 && v_pc <= 0x801F1F0C { f_801f1e88(n); }
                        else                         if v_pc >= 0x801F1F20 && v_pc <= 0x801F1FBC { f_801f1f20(n); }
                        else                         if v_pc >= 0x801F1FD4 && v_pc <= 0x801F1FEC { f_801f1fd4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x801F0010 || nxt > 0x801F1FEC { return; }
    }
}

pub fn f_801f0010(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0010 => {
                cyc += 2;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                cur_pc = 0x801F0014;
            }
            0x801F0014 => {
                cyc += 12;
                n.r[8] = 0x80000u64;
                n.r[8] = n.r[8] | 0x200u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF2000000u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[24] = n.r[13] & 0xFFFu64;
                n.r[11] = ((n.r[24] as u32) << 12) as i32 as i64 as u64;
                cur_pc = 0x801F0040;
            }
            0x801F0040 => {
                cyc += 21;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.r[10] = n.r[11] | n.r[1];
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFE4000000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1F)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0xFFFu64;
                n.r[25] = ((n.r[15] as u32) << 12) as i32 as i64 as u64;
                n.r[13] = n.r[25] | 0x7Cu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[11] as u32);
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F0090;
            }
            0x801F0090 => {
                cyc += 2;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F0094; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0094(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0094 => {
                cyc += 12;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[10] as u32);
                n.r[25] = n.r[15] & 0xFFFu64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 12) as i32 as i64 as u64;
                n.r[24] = n.r[13] | n.r[1];
                n.r[8] = n.r[12] & 0xFFFu64;
                n.r[9] = n.r[24] | n.r[8];
                n.w32(n.r[14] as u32, n.r[9] as u32);
                cur_pc = 0x801F00C0;
            }
            0x801F00C0 => {
                cyc += 21;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x120)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x11C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[10] = n.r[11] & 0xFFFu64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = n.r[8] & 0xFFFu64;
                n.r[12] = ((n.r[10] as u32) << 12) as i32 as i64 as u64;
                n.r[14] = n.r[12] | n.r[9];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[13] as u32);
                n.w32(n.r[10] as u32, n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                cur_pc = 0x801F0110;
            }
            0x801F0110 => {
                cyc += 2;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F0114; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0114(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0114 => {
                cyc += 12;
                n.r[13] = 0xFFFFFFFFB2000000u64;
                n.r[8] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[12] = n.r[8] & 0xFFFFu64;
                n.r[9] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[10] = 0x4000000u64;
                n.r[10] = n.r[10] | 0x400u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x801F0140;
            }
            0x801F0140 => {
                cyc += 9;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[25] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x124)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x124), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801EFEC0; return;
                } else {
                    cur_pc = 0x801F0164;
                }
            }
            0x801F0164 => {
                cyc += 23;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFE7000000u64;
                n.r[24] = 0xFFFFFFFFFA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[14] as u32);
                n.w32(n.r[25] as u32, n.r[15] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(0xFFFFFEC0)) as i32 as i64 as u64;
                n.r[1] = if n.r[14] < 0xFFu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F01C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F01C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f01c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F01C0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[14];
                if b_taken {
                    cur_pc = 0x801F01CC;
                } else {
                    cur_pc = 0x801F01C8;
                }
            }
            0x801F01C8 => {
                cyc += 2;
                n.r[16] = 0xFFu64;
                cur_pc = 0x801F01CC;
            }
            0x801F01CC => {
                cyc += 32;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFF000000u64;
                n.r[1] = n.r[1] | 0x2800u64;
                n.r[15] = n.r[16] & 0xFFu64;
                n.r[25] = n.r[15] | n.r[1];
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFFD700000u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x59D8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5700000u64;
                n.r[11] = 0x7080000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[11] = n.r[11] | 0x200u64;
                n.r[12] = 0xFFFFFFFFE6000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                cur_pc = 0x801F0248;
            }
            0x801F0248 => {
                cyc += 2;
                n.r[10] = 0x71D0000u64;
                n.cycles = cyc; n.pc = 0x801F024C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f024c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F024C => {
                cyc += 32;
                n.r[10] = n.r[10] | 0xF19Au64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[8] as u32);
                n.w32(n.r[9] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[25] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFF5680000u64;
                n.r[11] = n.r[11] | 0xA00u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[24] = 0x80000u64;
                n.r[24] = n.r[24] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                cur_pc = 0x801F02C8;
            }
            0x801F02C8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x801F02CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f02cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F02CC => {
                cyc += 32;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[13] as u32);
                n.w32(n.r[10] as u32, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[25] = 0x90000u64;
                n.r[25] = n.r[25] | 0xC05Cu64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFE44A0000u64;
                n.r[24] = n.r[24] | 0xB0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[12] = 0x400000u64;
                n.r[12] = n.r[12] | 0x50u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFB3000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB2000000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                cur_pc = 0x801F0348;
            }
            0x801F0348 => {
                cyc += 2;
                n.r[9] = 0x4000000u64;
                n.cycles = cyc; n.pc = 0x801F034C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f034c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F034C => {
                cyc += 28;
                n.r[9] = n.r[9] | 0x400u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBA000000u64;
                n.r[13] = n.r[13] | 0x1301u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[24] as u32);
                n.w32(n.r[12] as u32, n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = 0x80000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[25] as u32);
                n.w32(n.r[11] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[10] as u32);
                cur_pc = 0x801F03B8;
            }
            0x801F03B8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0xDDu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F04F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F03CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f03cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F03CC => {
                cyc += 33;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[10] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[10] = n.r[10] | 0x1402u64;
                n.r[14] = 0xFFFFFFFFB9000000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[14] = n.r[14] | 0x31Du64;
                n.r[25] = 0x500000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[11] as u32);
                n.w32(n.r[24] as u32, n.r[10] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0x4240u64;
                n.r[24] = 0xFFFFFFFFFCFF0000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[24] = n.r[24] | 0xFFFFu64;
                n.r[1] = 0xFFFFFFFFFFFF0000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x801F044C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f044c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F044C => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFFFD0000u64;
                n.r[12] = n.r[12] | 0xF6FBu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFA000000u64;
                n.r[1] = n.r[1] | 0x24DCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[10] as u32);
                n.w32(n.r[8] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF64F0000u64;
                n.r[10] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x1Eu64;
                n.divu(n.r[24] as u32, n.r[1] as u32);
                n.r[8] = n.lo;
                n.r[12] = n.r[8] & 0xFFu64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[12] as u32);
                cur_pc = 0x801F04CC;
            }
            0x801F04CC => {
                cyc += 10;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[25] = n.r[25] | 0xC3BCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.cycles = cyc; n.pc = 0x801F04F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f04f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F04F0 => {
                cyc += 24;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFE9000000u64;
                n.r[25] = 0xFFFFFFFFB8000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[24] as u32);
                n.w32(n.r[12] as u32, n.r[8] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x128), n.r[15] as u32);
                n.w32(n.r[13] as u32, n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), 0u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x12C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x128)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                cur_pc = 0x801F054C;
            }
            0x801F054C => {
                cyc += 6;
                n.r[8] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0xFFFFB750)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as i32) >> 3) as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F88), n.r[9] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x130)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F0570 => {
                cyc += 11;
                n.r[1] = 0x437A0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 6, 4, 0);
                n.r[1] = 0x401C0000u64;
                n.fpu_d(2, 10, 6, 8);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.cycles = cyc; n.pc = 0x801F0598; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0598(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0598 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.fpu_d(3, 18, 10, 16);
                n.fpu_d(32, 4, 18, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x18));
                cur_pc = 0x801F05B0;
            }
            0x801F05B0 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                cur_pc = 0x801F05B4;
            }
            0x801F05B4 => {
                cyc += 16;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[14] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_s(2, 16, 8, 10);
                n.fpu_mtc1(8, n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                cur_pc = 0x801F05F0;
            }
            0x801F05F0 => {
                cyc += 11;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 8);
                n.r[14] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.fpu_s(1, 4, 16, 18);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x801F0618; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0618(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0618 => {
                cyc += 7;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(2, 18, 10, 16);
                n.fpu_s(13, 6, 4, 0);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                cur_pc = 0x801F0630;
            }
            0x801F0630 => {
                cyc += 2;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                cur_pc = 0x801F0634;
            }
            0x801F0634 => {
                cyc += 16;
                n.r[24] = n.fpu_mfc1(6);
                n.fpu_s(1, 6, 18, 4);
                n.w32((n.r[1] as u32).wrapping_add(0x7290), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[9] as u32) << 5) as i32 as i64 as u64;
                n.fpu_s(13, 8, 6, 0);
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 5) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.fpu_mfc1(8);
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7390), n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7490), n.r[10] as u32);
                cur_pc = 0x801F0670;
            }
            0x801F0670 => {
                cyc += 10;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7590), n.r[8] as u32);
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F05B4; return;
                } else {
                    cur_pc = 0x801F0698;
                }
            }
            0x801F0698 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F05B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F06AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f06ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F06AC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                cur_pc = 0x801F06B0;
            }
            0x801F06B0 => {
                cyc += 32;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7290)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7390)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[12] as u32);
                n.r[1] = 0x437A0000u64;
                n.fpu_mtc1(18, n.r[9] as u32);
                n.fpu_w(32, 16, 10);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_w(32, 4, 18);
                n.fpu_s(2, 8, 16, 16);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80210000u64;
                n.fpu_s(2, 10, 4, 4);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC));
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(2, 4, 6, 6);
                n.r[14] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                n.fpu_s(0, 18, 8, 10);
                n.fpu_s(0, 0, 18, 4);
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x1040));
                cur_pc = 0x801F072C;
            }
            0x801F072C => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.cycles = cyc; n.pc = 0x801F0730; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0730(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0730 => {
                cyc += 32;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_s(4, 0, 0, 0);
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(3, 10, 16, 8);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_s(33, 6, 10, 0);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 4, 6, 18);
                n.fpu_s(3, 6, 8, 10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_d(13, 16, 4, 0);
                n.r[11] = n.fpu_mfc1(16);
                n.w16((n.r[1] as u32).wrapping_add(0x5A88), n.r[11] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x1038));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x7490)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(33, 18, 6, 0);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 16, 18, 4);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(3, 18, 10, 6);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x10));
                cur_pc = 0x801F07AC;
            }
            0x801F07AC => {
                cyc += 2;
                n.fpu_d(13, 8, 16, 0);
                n.cycles = cyc; n.pc = 0x801F07B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f07b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F07B0 => {
                cyc += 32;
                n.r[25] = n.fpu_mfc1(8);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8A), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x1030));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7590)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(33, 4, 18, 0);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 8, 4, 16);
                n.r[25] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(3, 4, 6, 18);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_d(13, 10, 8, 0);
                n.r[9] = n.fpu_mfc1(10);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8C), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5A90), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5A92), n.r[24] as u16);
                cur_pc = 0x801F082C;
            }
            0x801F082C => {
                cyc += 2;
                n.r[1] = 0x42FE0000u64;
                n.cycles = cyc; n.pc = 0x801F0830; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0830(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0830 => {
                cyc += 32;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 4, 16);
                n.fpu_s(3, 4, 6, 18);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x8));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(13, 10, 8, 0);
                n.r[10] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = n.fpu_mfc1(10);
                n.w8((n.r[1] as u32).wrapping_add(0x5A94), n.r[14] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = 0xFFu64;
                n.fpu_s(2, 8, 4, 16);
                n.fpu_s(3, 4, 6, 18);
                n.fpu_s(13, 10, 8, 0);
                n.r[13] = n.fpu_mfc1(10);
                n.w8((n.r[1] as u32).wrapping_add(0x5A95), n.r[13] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x801F08AC;
            }
            0x801F08AC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x801F08B0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f08b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F08B0 => {
                cyc += 11;
                n.fpu_s(2, 8, 4, 16);
                n.fpu_s(13, 10, 8, 0);
                n.r[8] = n.fpu_mfc1(10);
                n.w8((n.r[1] as u32).wrapping_add(0x5A96), n.r[8] as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A97), n.r[14] as u8);
                n.r[1] = if (n.r[13] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F06B0; return;
                } else {
                    cur_pc = 0x801F08DC;
                }
            }
            0x801F08DC => {
                cyc += 4;
                n.r[25] = 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.cycles = cyc; n.pc = 0x801F08E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f08e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F08E8 => {
                cyc += 30;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7290)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7390)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[8] as u32);
                n.r[1] = 0x437A0000u64;
                n.fpu_mtc1(4, n.r[15] as u32);
                n.fpu_w(32, 18, 6);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_w(32, 16, 4);
                n.fpu_s(2, 10, 18, 18);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 6, 16, 16);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0xC));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_s(2, 16, 8, 8);
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x801F095C;
            }
            0x801F095C => {
                cyc += 4;
                n.fpu_s(0, 4, 10, 6);
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(0, 0, 4, 16);
                n.cycles = cyc; n.pc = 0x801F0968; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0968(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0968 => {
                cyc += 30;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x1028));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_s(4, 0, 0, 0);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(3, 6, 18, 10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_s(33, 8, 6, 0);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 16, 8, 4);
                n.fpu_s(3, 8, 10, 6);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_d(13, 18, 16, 0);
                n.r[14] = n.fpu_mfc1(18);
                n.w16((n.r[1] as u32).wrapping_add(0x5A88), n.r[14] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x1020));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_s(33, 4, 8, 0);
                cur_pc = 0x801F09DC;
            }
            0x801F09DC => {
                cyc += 4;
                n.fpu_s(7, 8, 6, 0);
                n.fpu_d(2, 18, 4, 16);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.cycles = cyc; n.pc = 0x801F09E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f09e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F09E8 => {
                cyc += 30;
                n.r[14] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(3, 16, 8, 4);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(13, 10, 18, 0);
                n.r[8] = n.fpu_mfc1(10);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8A), n.r[8] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x1018));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7490)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_s(33, 18, 16, 0);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 6, 18, 10);
                n.r[10] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(3, 18, 4, 16);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_d(13, 8, 6, 0);
                n.r[12] = n.fpu_mfc1(8);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8C), n.r[12] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                cur_pc = 0x801F0A5C;
            }
            0x801F0A5C => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F0A68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0a68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0A68 => {
                cyc += 30;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x7590)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5A90), n.r[8] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5A92), n.r[12] as u16);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 6, 18, 10);
                n.fpu_s(3, 18, 4, 16);
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_s(13, 8, 6, 0);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.fpu_mfc1(8);
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A94), n.r[24] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                cur_pc = 0x801F0ADC;
            }
            0x801F0ADC => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = 0xFFu64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F0AE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0ae8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0AE8 => {
                cyc += 30;
                n.fpu_s(7, 16, 4, 0);
                n.fpu_s(2, 6, 18, 10);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(3, 10, 16, 18);
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_s(13, 8, 6, 0);
                n.r[11] = n.fpu_mfc1(8);
                n.w8((n.r[1] as u32).wrapping_add(0x5A95), n.r[11] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[9] as u32);
                n.fpu_s(2, 8, 10, 6);
                n.fpu_s(13, 4, 8, 0);
                n.r[25] = n.fpu_mfc1(4);
                n.w8((n.r[1] as u32).wrapping_add(0x5A96), n.r[25] as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A97), n.r[10] as u8);
                n.r[1] = if (n.r[9] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F08E8; return;
                } else {
                    cur_pc = 0x801F0B60;
                }
            }
            0x801F0B60 => {
                cyc += 4;
                n.r[13] = 0x80u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.cycles = cyc; n.pc = 0x801F0B6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0b6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0B6C => {
                cyc += 30;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7290)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7390)) as i32 as i64 as u64;
                n.fpu_mtc1(16, n.r[15] as u32);
                n.r[1] = 0x437A0000u64;
                n.fpu_mtc1(10, n.r[11] as u32);
                n.fpu_w(32, 18, 16);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_w(32, 6, 10);
                n.fpu_s(2, 4, 18, 18);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 16, 6, 6);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_s(2, 6, 8, 8);
                n.r[8] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x801F0BE0;
            }
            0x801F0BE0 => {
                cyc += 4;
                n.fpu_s(0, 10, 4, 16);
                n.r[8] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(0, 0, 10, 6);
                n.cycles = cyc; n.pc = 0x801F0BEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0bec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0BEC => {
                cyc += 30;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x1010));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_s(4, 0, 0, 0);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(3, 16, 18, 4);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_s(33, 8, 16, 0);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 6, 8, 10);
                n.fpu_s(3, 8, 4, 16);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_d(13, 18, 6, 0);
                n.r[10] = n.fpu_mfc1(18);
                n.w16((n.r[1] as u32).wrapping_add(0x5A88), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x1008));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_s(33, 10, 8, 0);
                cur_pc = 0x801F0C60;
            }
            0x801F0C60 => {
                cyc += 4;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 18, 10, 6);
                n.r[10] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F0C6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0c6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0C6C => {
                cyc += 30;
                n.r[13] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(3, 10, 16, 8);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(13, 4, 18, 0);
                n.r[15] = n.fpu_mfc1(4);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8A), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x1000));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7490)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_s(33, 6, 10, 0);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 4, 6, 18);
                n.r[14] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(3, 6, 8, 10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_d(13, 16, 4, 0);
                n.r[24] = n.fpu_mfc1(16);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8C), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[24] = 0xFFFFFFFF80210000u64;
                cur_pc = 0x801F0CE0;
            }
            0x801F0CE0 => {
                cyc += 4;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x7590)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F0CEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0cec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0CEC => {
                cyc += 30;
                n.w16((n.r[1] as u32).wrapping_add(0x5A90), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5A92), n.r[24] as u16);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 6, 18);
                n.fpu_s(3, 6, 8, 10);
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(13, 16, 4, 0);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = n.fpu_mfc1(16);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A94), n.r[25] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                cur_pc = 0x801F0D60;
            }
            0x801F0D60 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = 0xFFu64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F0D6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0d6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0D6C => {
                cyc += 28;
                n.fpu_s(2, 4, 6, 18);
                n.fpu_s(3, 6, 8, 10);
                n.r[24] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_s(13, 16, 4, 0);
                n.r[8] = n.fpu_mfc1(16);
                n.w8((n.r[1] as u32).wrapping_add(0x5A95), n.r[8] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.fpu_s(2, 4, 6, 18);
                n.fpu_s(13, 16, 4, 0);
                n.r[13] = n.fpu_mfc1(16);
                n.w8((n.r[1] as u32).wrapping_add(0x5A96), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A97), n.r[14] as u8);
                n.r[1] = if (n.r[12] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F0B6C; return;
                } else {
                    cur_pc = 0x801F0DDC;
                }
            }
            0x801F0DDC => {
                cyc += 4;
                n.r[9] = 0xC0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.cycles = cyc; n.pc = 0x801F0DE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0de8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0DE8 => {
                cyc += 30;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[24] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7290)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7390)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[11] as u32);
                n.r[1] = 0x437A0000u64;
                n.fpu_mtc1(6, n.r[8] as u32);
                n.fpu_w(32, 10, 8);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_w(32, 18, 6);
                n.fpu_s(2, 16, 10, 10);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 18, 18);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0xC));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 4, 4);
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x801F0E5C;
            }
            0x801F0E5C => {
                cyc += 4;
                n.fpu_s(0, 6, 16, 8);
                n.r[15] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(0, 0, 6, 18);
                n.cycles = cyc; n.pc = 0x801F0E68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0e68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0E68 => {
                cyc += 30;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0xFF8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_s(4, 0, 0, 0);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(3, 8, 10, 16);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_s(33, 4, 8, 0);
                n.fpu_s(7, 8, 16, 0);
                n.fpu_d(2, 18, 4, 6);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(3, 6, 8, 4);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_d(13, 10, 18, 0);
                n.r[14] = n.fpu_mfc1(10);
                n.w16((n.r[1] as u32).wrapping_add(0x5A88), n.r[14] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0xFF0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F0EDC;
            }
            0x801F0EDC => {
                cyc += 4;
                n.fpu_s(33, 18, 6, 0);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 16, 18, 10);
                n.cycles = cyc; n.pc = 0x801F0EE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0ee8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0EE8 => {
                cyc += 30;
                n.r[14] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(3, 18, 4, 6);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(13, 8, 16, 0);
                n.r[11] = n.fpu_mfc1(8);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8A), n.r[11] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0xFE8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7490)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_s(33, 10, 18, 0);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 8, 10, 16);
                n.r[10] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(3, 10, 6, 18);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_d(13, 4, 8, 0);
                n.fpu_s(7, 18, 6, 0);
                n.r[25] = n.fpu_mfc1(4);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8C), n.r[25] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                cur_pc = 0x801F0F5C;
            }
            0x801F0F5C => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F0F68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0f68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0F68 => {
                cyc += 30;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x7590)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5A90), n.r[11] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5A92), n.r[25] as u16);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 10, 16);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.r[9] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_s(3, 16, 18, 10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xC));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_s(13, 4, 8, 0);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = n.fpu_mfc1(4);
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A94), n.r[13] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                cur_pc = 0x801F0FDC;
            }
            0x801F0FDC => {
                cyc += 4;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F0FE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f0fe8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F0FE8 => {
                cyc += 30;
                n.r[10] = 0xFFu64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 16, 8);
                n.fpu_s(3, 16, 18, 10);
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 4, 0);
                n.r[15] = n.fpu_mfc1(6);
                n.w8((n.r[1] as u32).wrapping_add(0x5A95), n.r[15] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.fpu_s(2, 4, 16, 8);
                n.fpu_s(13, 6, 4, 0);
                n.r[9] = n.fpu_mfc1(6);
                n.w8((n.r[1] as u32).wrapping_add(0x5A96), n.r[9] as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A97), n.r[10] as u8);
                n.r[1] = if (n.r[24] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F0DE8; return;
                } else {
                    cur_pc = 0x801F1060;
                }
            }
            0x801F1060 => {
                cyc += 4;
                n.r[12] = 0x100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.cycles = cyc; n.pc = 0x801F106C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f106c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F106C => {
                cyc += 30;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[25] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7290)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7390)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[8] as u32);
                n.r[1] = 0x437A0000u64;
                n.fpu_mtc1(16, n.r[15] as u32);
                n.fpu_w(32, 10, 18);
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_w(32, 8, 16);
                n.fpu_s(2, 6, 10, 10);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 8, 8);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xC));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 4, 4);
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                cur_pc = 0x801F10E0;
            }
            0x801F10E0 => {
                cyc += 4;
                n.fpu_s(0, 16, 6, 18);
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(0, 0, 16, 10);
                n.cycles = cyc; n.pc = 0x801F10EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f10ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F10EC => {
                cyc += 30;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0xFE0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_s(4, 0, 0, 0);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(3, 6, 4, 8);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_s(33, 18, 6, 0);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 10, 18, 16);
                n.fpu_s(3, 18, 8, 6);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_d(13, 4, 10, 0);
                n.r[10] = n.fpu_mfc1(4);
                n.w16((n.r[1] as u32).wrapping_add(0x5A88), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0xFD8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_s(33, 16, 18, 0);
                cur_pc = 0x801F1160;
            }
            0x801F1160 => {
                cyc += 4;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 4, 16, 10);
                n.r[10] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F116C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f116c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F116C => {
                cyc += 30;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(3, 16, 6, 18);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_d(13, 8, 4, 0);
                n.r[8] = n.fpu_mfc1(8);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8A), n.r[8] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0xFD0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7490)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_s(33, 10, 16, 0);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 8, 10, 4);
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(3, 10, 18, 16);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(13, 6, 8, 0);
                n.r[13] = n.fpu_mfc1(6);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8C), n.r[13] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = 0xFFFFFFFF80210000u64;
                cur_pc = 0x801F11E0;
            }
            0x801F11E0 => {
                cyc += 4;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x7590)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F11EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f11ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F11EC => {
                cyc += 30;
                n.w16((n.r[1] as u32).wrapping_add(0x5A90), n.r[8] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5A92), n.r[13] as u16);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 10, 4);
                n.fpu_s(3, 10, 18, 16);
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(13, 6, 8, 0);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xC));
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = n.fpu_mfc1(6);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A94), n.r[9] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                cur_pc = 0x801F1260;
            }
            0x801F1260 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = 0xFFu64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F126C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f126c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F126C => {
                cyc += 28;
                n.fpu_s(2, 8, 10, 4);
                n.fpu_s(3, 10, 18, 16);
                n.r[13] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_s(13, 6, 8, 0);
                n.r[11] = n.fpu_mfc1(6);
                n.w8((n.r[1] as u32).wrapping_add(0x5A95), n.r[11] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.fpu_s(2, 8, 10, 4);
                n.fpu_s(13, 6, 8, 0);
                n.r[12] = n.fpu_mfc1(6);
                n.w8((n.r[1] as u32).wrapping_add(0x5A96), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A97), n.r[14] as u8);
                n.r[1] = if (n.r[25] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F106C; return;
                } else {
                    cur_pc = 0x801F12DC;
                }
            }
            0x801F12DC => {
                cyc += 4;
                n.r[24] = 0x140u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.cycles = cyc; n.pc = 0x801F12E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f12e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F12E8 => {
                cyc += 30;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7290)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x7390)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[15] as u32);
                n.r[1] = 0x437A0000u64;
                n.fpu_mtc1(10, n.r[11] as u32);
                n.fpu_w(32, 16, 18);
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_w(32, 4, 10);
                n.fpu_s(2, 6, 16, 16);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 4, 4);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_s(7, 4, 8, 0);
                n.fpu_s(2, 16, 8, 8);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_s(0, 10, 6, 18);
                cur_pc = 0x801F135C;
            }
            0x801F135C => {
                cyc += 4;
                n.r[10] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(0, 0, 10, 16);
                n.cycles = cyc; n.pc = 0x801F1368; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1368(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1368 => {
                cyc += 30;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0xFC8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_s(4, 0, 0, 0);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.fpu_swc1(0, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(3, 18, 4, 6);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_s(33, 10, 18, 0);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 8, 10, 16);
                n.fpu_s(3, 10, 6, 18);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xC));
                n.fpu_d(13, 4, 8, 0);
                n.r[14] = n.fpu_mfc1(4);
                n.w16((n.r[1] as u32).wrapping_add(0x5A88), n.r[14] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0xFC0));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F13DC;
            }
            0x801F13DC => {
                cyc += 4;
                n.fpu_s(33, 16, 10, 0);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_d(2, 4, 16, 8);
                n.cycles = cyc; n.pc = 0x801F13E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f13e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F13E8 => {
                cyc += 30;
                n.r[14] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.fpu_s(3, 16, 18, 10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_d(13, 6, 4, 0);
                n.r[15] = n.fpu_mfc1(6);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8A), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0xFB8));
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x7490)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_s(33, 8, 16, 0);
                n.fpu_s(7, 16, 10, 0);
                n.fpu_d(2, 6, 8, 4);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.r[10] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.fpu_s(3, 4, 16, 8);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(13, 18, 6, 0);
                n.r[9] = n.fpu_mfc1(18);
                n.w16((n.r[1] as u32).wrapping_add(0x5A8C), n.r[9] as u16);
                cur_pc = 0x801F145C;
            }
            0x801F145C => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F1468; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1468(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1468 => {
                cyc += 30;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x7590)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5A90), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0x5A92), n.r[9] as u16);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 4, 6);
                n.fpu_s(3, 4, 16, 8);
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_s(13, 10, 18, 0);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xC));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = n.fpu_mfc1(10);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A94), n.r[12] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                cur_pc = 0x801F14DC;
            }
            0x801F14DC => {
                cyc += 4;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F14E8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f14e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F14E8 => {
                cyc += 30;
                n.r[10] = 0xFFu64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 4, 6);
                n.fpu_s(3, 4, 16, 8);
                n.r[9] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.fpu_s(13, 10, 18, 0);
                n.r[8] = n.fpu_mfc1(10);
                n.w8((n.r[1] as u32).wrapping_add(0x5A95), n.r[8] as u8);
                n.r[1] = 0x42FE0000u64;
                n.fpu_mtc1(6, n.r[1] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.fpu_s(2, 18, 4, 6);
                n.fpu_s(13, 10, 18, 0);
                n.r[24] = n.fpu_mfc1(10);
                n.w8((n.r[1] as u32).wrapping_add(0x5A96), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5A97), n.r[10] as u8);
                n.r[1] = if (n.r[13] as i64) < (64i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F12E8; return;
                } else {
                    cur_pc = 0x801F1560;
                }
            }
            0x801F1560 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1568(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1568 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF50)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[15] = 0x690000u64;
                n.r[24] = 0x670000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC900)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFB550)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[25] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA8), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[4] = n.r[24];
                n.r[6] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[7] = 0xDu64;
                n.w32((n.r[29] as u32).wrapping_add(0xAC), n.r[14] as u32);
                n.r[31] = 0xFFFFFFFF801F15B4u64;
                n.r[5] = n.r[14];
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x801F15B4 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), 0u32);
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0xFFFF9A00)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x728C), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x801F15DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f15dc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F15DC => {
                cyc += 18;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[25] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 11) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1800)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xFFFFD000)) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5A70), n.r[10] as u32);
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F15DC; return; }
                    cur_pc = 0x801F15DC;
                } else {
                    cur_pc = 0x801F1624;
                }
            }
            0x801F1624 => {
                cyc += 14;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0xFFFFD000)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5A7C), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0xFFFFE000)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5A80), n.r[13] as u32);
                n.r[1] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0xFFFFF000)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_add(0x5A84), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF801F165Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x801F0570; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f165c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F165C => {
                cyc += 14;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBB000000u64;
                n.r[10] = n.r[10] | 0x2001u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[15] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.r[12] = n.r[12] | 0x8000u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x90), 0u32);
                cur_pc = 0x801F1690;
            }
            0x801F1690 => {
                cyc += 20;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[9] = 0x4700000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[8] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                n.r[9] = n.r[9] | 0x80u64;
                n.w32(n.r[15] as u32, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80210000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5A88)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[13] = 0x8u64;
                cur_pc = 0x801F16DC;
            }
            0x801F16DC => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x9C), 0u32);
                n.cycles = cyc; n.pc = 0x801F16E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f16e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F16E4 => {
                cyc += 12;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[1] = 0x4000000u64;
                n.r[15] = n.r[9] | 0x70u64;
                n.r[10] = n.r[15] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = n.r[11] | n.r[1];
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                cur_pc = 0x801F1710;
            }
            0x801F1710 => {
                cyc += 15;
                n.r[25] = n.r[12] | 0x80u64;
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x8C)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5A88)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x98), 0u32);
                cur_pc = 0x801F1748;
            }
            0x801F1748 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), 0u32);
                n.r[8] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F175C;
            }
            0x801F175C => {
                cyc += 3;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[24] as u32);
                cur_pc = 0x801F1764;
            }
            0x801F1764 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x80), 0u32);
                n.cycles = cyc; n.pc = 0x801F176C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f176c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F176C => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[15] = 0x10u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as i32) >> (n.r[9] as u32 & 31)) as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as i32) >> 2) as i64 as u64;
                n.multu(n.r[11] as u32, n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[13] as u32);
                cur_pc = 0x801F1790;
            }
            0x801F1790 => {
                cyc += 15;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[9] = n.r[15] & 0xFFFu64;
                n.r[1] = 0xFFFFFFFFFD100000u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                n.r[14] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[14] as u32);
                n.r[10] = n.r[9] | n.r[1];
                n.multu(n.r[11] as u32, n.r[11] as u32);
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.r[8] = n.lo;
                cur_pc = 0x801F17C8;
            }
            0x801F17C8 => {
                cyc += 6;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[8] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                cur_pc = 0x801F17DC;
            }
            0x801F17DC => {
                cyc += 3;
                n.r[8] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                cur_pc = 0x801F17E4;
            }
            0x801F17E4 => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32) << 5) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F17EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f17ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F17EC => {
                cyc += 10;
                n.r[11] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                cur_pc = 0x801F1810;
            }
            0x801F1810 => {
                cyc += 15;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[25] as u32);
                cur_pc = 0x801F1848;
            }
            0x801F1848 => {
                cyc += 6;
                n.r[13] = n.r[24] & 0x1FFu64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32) << 9) as i32 as i64 as u64;
                n.r[9] = n.r[11] | n.r[1];
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x801F185C;
            }
            0x801F185C => {
                cyc += 3;
                n.r[10] = n.r[15] & 0x1FFu64;
                n.r[12] = n.r[9] | n.r[10];
                cur_pc = 0x801F1864;
            }
            0x801F1864 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[8] as u32);
                n.w32(n.r[14] as u32, n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x801F186C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f186c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F186C => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = 0x7000000u64;
                n.r[11] = 0xFFFFFFFFF4000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[1] = 0x7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x801F1890;
            }
            0x801F1890 => {
                cyc += 15;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[11] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0xFFFu64;
                n.r[14] = ((n.r[12] as u32) << 12) as i32 as i64 as u64;
                n.r[25] = n.r[14] | n.r[1];
                n.r[8] = n.r[25] | n.r[12];
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[13] as u32);
                cur_pc = 0x801F18C8;
            }
            0x801F18C8 => {
                cyc += 6;
                n.r[9] = n.r[15] & 0x1FFu64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 9) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF5100000u64;
                n.r[14] = n.r[10] | n.r[1];
                cur_pc = 0x801F18DC;
            }
            0x801F18DC => {
                cyc += 3;
                n.r[11] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = n.r[25] & 0x1FFu64;
                cur_pc = 0x801F18E4;
            }
            0x801F18E4 => {
                cyc += 3;
                n.r[8] = n.r[14] | n.r[12];
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x801F18EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f18ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F18EC => {
                cyc += 10;
                n.w32(n.r[24] as u32, n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFF2000000u64;
                n.r[11] = n.r[13] & 0x7u64;
                n.r[9] = n.r[13] & 0xFu64;
                n.r[10] = ((n.r[9] as u32) << 10) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 24) as i32 as i64 as u64;
                n.r[25] = n.r[15] | n.r[10];
                cur_pc = 0x801F1910;
            }
            0x801F1910 => {
                cyc += 15;
                n.r[14] = n.r[25] | n.r[9];
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[8] as u32);
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                n.r[25] = ((n.r[15] as i32) >> (n.r[10] as u32 & 31)) as i64 as u64;
                n.r[9] = n.r[25] & 0xFFFu64;
                n.r[24] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                cur_pc = 0x801F1948;
            }
            0x801F1948 => {
                cyc += 6;
                n.r[11] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32) << 12) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as i32) >> (n.r[10] as u32 & 31)) as i64 as u64;
                n.r[15] = n.r[13] & 0xFFFu64;
                cur_pc = 0x801F195C;
            }
            0x801F195C => {
                cyc += 3;
                n.r[12] = n.r[14] | n.r[1];
                n.r[25] = n.r[12] | n.r[15];
                cur_pc = 0x801F1964;
            }
            0x801F1964 => {
                cyc += 3;
                n.w32(n.r[9] as u32, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F196C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f196c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F196C => {
                cyc += 10;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as i32) >> (n.r[10] as u32 & 31)) as i64 as u64;
                n.r[12] = n.r[13] & 0xFFFu64;
                n.r[15] = ((n.r[12] as u32) << 12) as i32 as i64 as u64;
                n.r[25] = n.r[10] & 0x7u64;
                cur_pc = 0x801F1990;
            }
            0x801F1990 => {
                cyc += 15;
                n.r[24] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 24) as i32 as i64 as u64;
                n.r[14] = n.r[9] | n.r[15];
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as i32) >> (n.r[10] as u32 & 31)) as i64 as u64;
                n.r[25] = n.r[12] & 0xFFFu64;
                n.r[9] = n.r[14] | n.r[25];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x80)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x84)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x7C)) as i32 as i64 as u64;
                cur_pc = 0x801F19C8;
            }
            0x801F19C8 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (5i64) { 1 } else { 0 };
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                cur_pc = 0x801F19DC;
            }
            0x801F19DC => {
                cyc += 3;
                n.r[10] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x7C), n.r[10] as u32);
                cur_pc = 0x801F19E4;
            }
            0x801F19E4 => {
                cyc += 3;
                n.w32((n.r[29] as u32).wrapping_add(0x80), n.r[9] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x84), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F176C; return;
                } else {
                    cur_pc = 0x801F19F0;
                }
            }
            0x801F19F0 => {
                cyc += 4;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1A10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F1A00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1a00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1A00 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                n.r[1] = 0x5u64;
                if b_taken {
                    cur_pc = 0x801F1A10;
                } else {
                    cur_pc = 0x801F1A08;
                }
            }
            0x801F1A08 => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1B8C; return;
                } else {
                    cur_pc = 0x801F1A10;
                }
            }
            0x801F1A10 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1AD4; return;
                } else {
                    cur_pc = 0x801F1A20;
                }
            }
            0x801F1A20 => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[13] as u32);
                n.w32(n.r[12] as u32, n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = n.r[25] & 0xFFu64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[8] = n.r[15] & 0xFFu64;
                n.r[24] = ((n.r[9] as u32) << 16) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x5A)) as i32 as i64 as u64;
                n.r[12] = n.r[10] & 0xFFu64;
                n.r[13] = n.r[24] | n.r[11];
                n.r[14] = n.r[13] | n.r[12];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[8] as u32);
                n.w32(n.r[11] as u32, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F1AA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1aa0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1AA0 => {
                cyc += 13;
                n.r[10] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = n.r[10] & 0xFFu64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x5A)) as i32 as i64 as u64;
                n.r[9] = n.r[14] & 0xFFu64;
                n.r[12] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = n.r[24] & 0xFFu64;
                n.r[8] = n.r[12] | n.r[15];
                n.r[25] = n.r[8] | n.r[11];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1D04; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F1AD4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1ad4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1AD4 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[9] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r[8] & 0xFFu64;
                n.r[13] = n.r[24] & 0xFFu64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[15] = n.r[12] & 0xFFu64;
                n.r[9] = n.r[25] | n.r[14];
                n.r[10] = n.r[9] | n.r[15];
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[13] as u32);
                n.w32(n.r[14] as u32, n.r[25] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F1B54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1b54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1B54 => {
                cyc += 14;
                n.r[12] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = n.r[9] & 0xFFu64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[11] = n.r[8] & 0xFFu64;
                n.r[10] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32).wrapping_add(0x5A)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r[14] & 0xFFu64;
                n.r[25] = n.r[10] | n.r[13];
                n.r[9] = n.r[25] | n.r[24];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1D04; return;
                } else {
                    cur_pc = 0x801F1B8C;
                }
            }
            0x801F1B8C => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[1] = 0x8u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1C50; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F1B9C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1b9c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1B9C => {
                cyc += 33;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[11] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = n.r[25] & 0xFFu64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x5A)) as i32 as i64 as u64;
                n.r[8] = n.r[15] & 0xFFu64;
                n.r[9] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = n.r[13] & 0xFFu64;
                n.r[10] = n.r[9] | n.r[11];
                n.r[14] = n.r[10] | n.r[12];
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[8] as u32);
                n.w32(n.r[11] as u32, n.r[9] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F1C1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1c1c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1C1C => {
                cyc += 13;
                n.r[13] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = n.r[13] & 0xFFu64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[24] = n.r[14] & 0xFFu64;
                n.r[12] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x5A)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = n.r[9] & 0xFFu64;
                n.r[8] = n.r[12] | n.r[15];
                n.r[25] = n.r[8] | n.r[11];
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1D04; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F1C50; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1c50(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1C50 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[11] = n.r[8] & 0xFFu64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[14] = n.r[10] & 0xFFu64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = n.r[25] | n.r[24];
                n.r[15] = n.r[9] & 0xFFu64;
                n.r[13] = n.r[12] | n.r[15];
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[10] as u32);
                n.w32(n.r[25] as u32, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F1CD0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1cd0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1CD0 => {
                cyc += 14;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[15] = n.r[12] & 0xFFu64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x5A)) as i32 as i64 as u64;
                n.r[11] = n.r[8] & 0xFFu64;
                n.r[13] = ((n.r[15] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = ((n.r[11] as u32) << 8) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[24] = n.r[25] & 0xFFu64;
                n.r[14] = n.r[13] | n.r[10];
                n.r[12] = n.r[14] | n.r[24];
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[12] as u32);
                cur_pc = 0x801F1D04;
            }
            0x801F1D04 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (7i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1748; return;
                } else {
                    cur_pc = 0x801F1D18;
                }
            }
            0x801F1D18 => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (7i64) { 1 } else { 0 };
                n.r[10] = n.r[13] ^ 0x8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[25] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x88), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F16E4; return;
                } else {
                    cur_pc = 0x801F1D38;
                }
            }
            0x801F1D38 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1690; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F1D4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1d4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1D4C => {
                cyc += 23;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFB8000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[12] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[15] as u32);
                n.w32(n.r[11] as u32, n.r[8] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as i32) >> 3) as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[15] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r[9];
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x801F1DA8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[31] = 0xFFFFFFFF801F1DC0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801FE760; return;
            }
            0x801F1DC0 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x801F1DD0;
                } else {
                    cur_pc = 0x801F1DC8;
                }
            }
            0x801F1DC8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1FEC; return;
                } else {
                    cur_pc = 0x801F1DD0;
                }
            }
            0x801F1DD0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF801F1DD8u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80264BA4; return;
            }
            0x801F1DD8 => {
                cyc += 3;
                n.r[1] = 0x3u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1DEC; return;
                } else {
                    cur_pc = 0x801F1DE4;
                }
            }
            0x801F1DE4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1FEC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F1DEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1dec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1DEC => {
                cyc += 11;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x801F1E38;
                } else {
                    cur_pc = 0x801F1E18;
                }
            }
            0x801F1E18 => {
                cyc += 6;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[13] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801F1E38;
                } else {
                    cur_pc = 0x801F1E30;
                }
            }
            0x801F1E30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801F1E3C;
                } else {
                    cur_pc = 0x801F1E38;
                }
            }
            0x801F1E38 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801F1E3C;
            }
            0x801F1E3C => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    cur_pc = 0x801F1E50;
                } else {
                    cur_pc = 0x801F1E44;
                }
            }
            0x801F1E44 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x801F1E58;
                } else {
                    cur_pc = 0x801F1E50;
                }
            }
            0x801F1E50 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1FEC; return;
                } else {
                    cur_pc = 0x801F1E58;
                }
            }
            0x801F1E58 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                cur_pc = 0x801F1E5C;
            }
            0x801F1E5C => {
                cyc += 11;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[9] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[8] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1EA8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F1E88; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1e88(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1E88 => {
                cyc += 6;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[14] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x801F1EA8;
                } else {
                    cur_pc = 0x801F1EA0;
                }
            }
            0x801F1EA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x801F1EAC;
                } else {
                    cur_pc = 0x801F1EA8;
                }
            }
            0x801F1EA8 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x801F1EAC;
            }
            0x801F1EAC => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1FD4; return;
                } else {
                    cur_pc = 0x801F1EB4;
                }
            }
            0x801F1EB4 => {
                cyc += 13;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80210000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFD810)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1F38; return;
                } else {
                    cur_pc = 0x801F1EE8;
                }
            }
            0x801F1EE8 => {
                cyc += 7;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[24] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                let b_taken = n.r[13] != n.r[14];
                if b_taken {
                    cur_pc = 0x801F1F0C;
                } else {
                    cur_pc = 0x801F1F04;
                }
            }
            0x801F1F04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1FEC; return;
                } else {
                    cur_pc = 0x801F1F0C;
                }
            }
            0x801F1F0C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (8i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1F38; return;
                } else {
                    n.cycles = cyc; n.pc = 0x801F1F20; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1f20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1F20 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x1C)) as i8 as i64 as u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1EE8; return;
                } else {
                    cur_pc = 0x801F1F38;
                }
            }
            0x801F1F38 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[12] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1FD4; return;
                } else {
                    cur_pc = 0x801F1F50;
                }
            }
            0x801F1F50 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[14] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                let b_taken = n.r[25] != n.r[11];
                if b_taken {
                    cur_pc = 0x801F1FA8;
                } else {
                    cur_pc = 0x801F1F6C;
                }
            }
            0x801F1F6C => {
                cyc += 13;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4B44)) as u64;
                n.r[24] = 0x1u64;
                n.r[14] = ((n.r[24] as u32) << (n.r[13] as u32 & 31)) as i32 as i64 as u64;
                n.r[25] = n.r[12] & n.r[14];
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x801F1FA8;
                } else {
                    cur_pc = 0x801F1FA0;
                }
            }
            0x801F1FA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1FEC; return;
                } else {
                    cur_pc = 0x801F1FA8;
                }
            }
            0x801F1FA8 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1FD4; return;
                } else {
                    cur_pc = 0x801F1FBC;
                }
            }
            0x801F1FBC => {
                cyc += 6;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x18)) as i8 as i64 as u64;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x801F1F50; return; }
                    cur_pc = 0x801F1F50;
                } else {
                    n.cycles = cyc; n.pc = 0x801F1FD4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_801f1fd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x801F1FD4 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (60i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x801F1E5C; return;
                } else {
                    cur_pc = 0x801F1FE8;
                }
            }
            0x801F1FE8 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x801F1FEC;
            }
            0x801F1FEC => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

