// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8026EFF4 {
            if v_pc < 0x8026E81C {
                if v_pc < 0x8026E3F4 {
                    if v_pc < 0x8026E1D0 {
                        if v_pc >= 0x8026E01C && v_pc <= 0x8026E098 { f_8026e01c(n); }
                        else                         if v_pc >= 0x8026E0C0 && v_pc <= 0x8026E144 { f_8026e0c0(n); }
                        else                         if v_pc >= 0x8026E148 && v_pc <= 0x8026E1CC { f_8026e148(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026E1D0 && v_pc <= 0x8026E260 { f_8026e1d0(n); }
                        else                         if v_pc >= 0x8026E270 && v_pc <= 0x8026E2FC { f_8026e270(n); }
                        else                         if v_pc >= 0x8026E30C && v_pc <= 0x8026E354 { f_8026e30c(n); }
                        else                         if v_pc >= 0x8026E38C && v_pc <= 0x8026E3E4 { f_8026e38c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026E5F8 {
                        if v_pc >= 0x8026E3F4 && v_pc <= 0x8026E494 { f_8026e3f4(n); }
                        else                         if v_pc >= 0x8026E4A4 && v_pc <= 0x8026E540 { f_8026e4a4(n); }
                        else                         if v_pc >= 0x8026E548 && v_pc <= 0x8026E5E4 { f_8026e548(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026E5F8 && v_pc <= 0x8026E63C { f_8026e5f8(n); }
                        else                         if v_pc >= 0x8026E670 && v_pc <= 0x8026E670 { f_8026e670(n); }
                        else                         if v_pc >= 0x8026E6F0 && v_pc <= 0x8026E74C { f_8026e6f0(n); }
                        else                         if v_pc >= 0x8026E794 && v_pc <= 0x8026E818 { f_8026e794(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8026EBEC {
                    if v_pc < 0x8026E99C {
                        if v_pc >= 0x8026E81C && v_pc <= 0x8026E844 { f_8026e81c(n); }
                        else                         if v_pc >= 0x8026E878 && v_pc <= 0x8026E878 { f_8026e878(n); }
                        else                         if v_pc >= 0x8026E8F8 && v_pc <= 0x8026E954 { f_8026e8f8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026E99C && v_pc <= 0x8026EA30 { f_8026e99c(n); }
                        else                         if v_pc >= 0x8026EA48 && v_pc <= 0x8026EAB4 { f_8026ea48(n); }
                        else                         if v_pc >= 0x8026EAEC && v_pc <= 0x8026EB38 { f_8026eaec(n); }
                        else                         if v_pc >= 0x8026EB6C && v_pc <= 0x8026EB6C { f_8026eb6c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026EDAC {
                        if v_pc >= 0x8026EBEC && v_pc <= 0x8026EBEC { f_8026ebec(n); }
                        else                         if v_pc >= 0x8026EC6C && v_pc <= 0x8026ECE0 { f_8026ec6c(n); }
                        else                         if v_pc >= 0x8026ECF4 && v_pc <= 0x8026ED50 { f_8026ecf4(n); }
                        else                         if v_pc >= 0x8026ED78 && v_pc <= 0x8026ED78 { f_8026ed78(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026EDAC && v_pc <= 0x8026EDAC { f_8026edac(n); }
                        else                         if v_pc >= 0x8026EE2C && v_pc <= 0x8026EE2C { f_8026ee2c(n); }
                        else                         if v_pc >= 0x8026EEAC && v_pc <= 0x8026EF50 { f_8026eeac(n); }
                        else                         if v_pc >= 0x8026EF54 && v_pc <= 0x8026EFEC { f_8026ef54(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8026F7B4 {
                if v_pc < 0x8026F440 {
                    if v_pc < 0x8026F1C4 {
                        if v_pc >= 0x8026EFF4 && v_pc <= 0x8026F098 { f_8026eff4(n); }
                        else                         if v_pc >= 0x8026F0A0 && v_pc <= 0x8026F124 { f_8026f0a0(n); }
                        else                         if v_pc >= 0x8026F12C && v_pc <= 0x8026F1AC { f_8026f12c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026F1C4 && v_pc <= 0x8026F268 { f_8026f1c4(n); }
                        else                         if v_pc >= 0x8026F274 && v_pc <= 0x8026F2D8 { f_8026f274(n); }
                        else                         if v_pc >= 0x8026F2FC && v_pc <= 0x8026F360 { f_8026f2fc(n); }
                        else                         if v_pc >= 0x8026F38C && v_pc <= 0x8026F3E4 { f_8026f38c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026F5EC {
                        if v_pc >= 0x8026F440 && v_pc <= 0x8026F4DC { f_8026f440(n); }
                        else                         if v_pc >= 0x8026F4E8 && v_pc <= 0x8026F528 { f_8026f4e8(n); }
                        else                         if v_pc >= 0x8026F548 && v_pc <= 0x8026F5E0 { f_8026f548(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026F5EC && v_pc <= 0x8026F658 { f_8026f5ec(n); }
                        else                         if v_pc >= 0x8026F65C && v_pc <= 0x8026F6C8 { f_8026f65c(n); }
                        else                         if v_pc >= 0x8026F6D0 && v_pc <= 0x8026F738 { f_8026f6d0(n); }
                        else                         if v_pc >= 0x8026F740 && v_pc <= 0x8026F7AC { f_8026f740(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8026FBE4 {
                    if v_pc < 0x8026F950 {
                        if v_pc >= 0x8026F7B4 && v_pc <= 0x8026F818 { f_8026f7b4(n); }
                        else                         if v_pc >= 0x8026F820 && v_pc <= 0x8026F8A8 { f_8026f820(n); }
                        else                         if v_pc >= 0x8026F8AC && v_pc <= 0x8026F948 { f_8026f8ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026F950 && v_pc <= 0x8026F9D0 { f_8026f950(n); }
                        else                         if v_pc >= 0x8026FA00 && v_pc <= 0x8026FA9C { f_8026fa00(n); }
                        else                         if v_pc >= 0x8026FAA4 && v_pc <= 0x8026FB1C { f_8026faa4(n); }
                        else                         if v_pc >= 0x8026FB3C && v_pc <= 0x8026FBBC { f_8026fb3c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8026FDD8 {
                        if v_pc >= 0x8026FBE4 && v_pc <= 0x8026FC10 { f_8026fbe4(n); }
                        else                         if v_pc >= 0x8026FC48 && v_pc <= 0x8026FC48 { f_8026fc48(n); }
                        else                         if v_pc >= 0x8026FCC8 && v_pc <= 0x8026FD44 { f_8026fcc8(n); }
                        else                         if v_pc >= 0x8026FD48 && v_pc <= 0x8026FD9C { f_8026fd48(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8026FDD8 && v_pc <= 0x8026FE6C { f_8026fdd8(n); }
                        else                         if v_pc >= 0x8026FE8C && v_pc <= 0x8026FF28 { f_8026fe8c(n); }
                        else                         if v_pc >= 0x8026FF30 && v_pc <= 0x8026FFA8 { f_8026ff30(n); }
                        else                         if v_pc >= 0x8026FFB4 && v_pc <= 0x8026FFFC { f_8026ffb4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8026E01C || nxt > 0x8026FFFC { return; }
    }
}

pub fn f_8026e01c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E01C => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[15] = n.r16((n.r[12] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[8] == n.r[15];
                if b_taken {
                    cur_pc = 0x8026E034;
                } else {
                    cur_pc = 0x8026E030;
                }
            }
            0x8026E030 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x8F), 0u64 as u8);
                cur_pc = 0x8026E034;
            }
            0x8026E034 => {
                cyc += 24;
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.divu(n.r[13] as u32, n.r[1] as u32);
                n.r[25] = n.r8((n.r[11] as u32).wrapping_add(0x14)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBA48)) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[24] as u32) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.w8((n.r[29] as u32).wrapping_add(0x8D), n.r[10] as u8);
                n.r[15] = n.r8((n.r[8] as u32).wrapping_add(0x26)) as u64;
                n.r[24] = n.r8((n.r[8] as u32).wrapping_add(0x1A)) as u64;
                n.r[9] = n.r8((n.r[11] as u32).wrapping_add(0x14)) as u64;
                n.divu(n.r[12] as u32, n.r[15] as u32);
                n.r[25] = n.lo;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8026E098;
                } else {
                    cur_pc = 0x8026E094;
                }
            }
            0x8026E094 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026E094); return;
            }
            0x8026E098 => {
                cyc += 10;
                n.divu(n.r[25] as u32, n.r[24] as u32);
                n.r[16] = n.hi;
                n.r[10] = n.r[16] & 0xFFu64;
                n.r[16] = n.r[10];
                n.w8(n.r[13] as u32, n.r[16] as u8);
                n.w8((n.r[29] as u32).wrapping_add(0x8C), n.r[16] as u8);
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x8C)) as u64;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x8D)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E0C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026E0C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e0c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E0C0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026E0C0); return;
            }
            0x8026E0C4 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E148; return;
                } else {
                    cur_pc = 0x8026E0CC;
                }
            }
            0x8026E0CC => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x8F)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x8026E0F4;
                } else {
                    cur_pc = 0x8026E0D8;
                }
            }
            0x8026E0D8 => {
                cyc += 7;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[25] as u32).wrapping_add(0x14)) as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x4568)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E148; return;
                } else {
                    cur_pc = 0x8026E0F4;
                }
            }
            0x8026E0F4 => {
                cyc += 14;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFBA98)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[11] as u32).wrapping_add(0x14)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[13] as u32) as u64;
                n.r[25] = n.r8((n.r[8] as u32).wrapping_add(0x1A)) as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.div(n.r[15] as i32, n.r[25] as i32);
                n.r[24] = n.hi;
                n.w8(n.r[13] as u32, n.r[24] as u8);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8026E130;
                } else {
                    cur_pc = 0x8026E12C;
                }
            }
            0x8026E12C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026E12C); return;
            }
            0x8026E130 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E148; return;
                } else {
                    cur_pc = 0x8026E13C;
                }
            }
            0x8026E13C => {
                cyc += 2;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E148; return;
                } else {
                    cur_pc = 0x8026E144;
                }
            }
            0x8026E144 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026E144); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e148(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E148 => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[11] as u32).wrapping_add(0x14)) as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x4568)) as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[12] as u32).wrapping_add(0x1B)) as u64;
                let b_taken = n.r[8] == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x8B), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E4CC; return;
                } else {
                    cur_pc = 0x8026E170;
                }
            }
            0x8026E170 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x8F)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E330; return;
                } else {
                    cur_pc = 0x8026E17C;
                }
            }
            0x8026E17C => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[25] != n.r[13];
                if b_taken {
                    cur_pc = 0x8026E1AC;
                } else {
                    cur_pc = 0x8026E190;
                }
            }
            0x8026E190 => {
                cyc += 4;
                n.r[9] = n.r16(n.r[11] as u32) as u64;
                n.r[10] = n.r[9] & 0x40u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8026E1AC;
                } else {
                    cur_pc = 0x8026E1A0;
                }
            }
            0x8026E1A0 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x8E)) as u64;
                n.r[12] = n.r[14] | 0x8u64;
                n.w8((n.r[29] as u32).wrapping_add(0x8E), n.r[12] as u8);
                cur_pc = 0x8026E1AC;
            }
            0x8026E1AC => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[15] = n.r16(n.r[8] as u32) as u64;
                n.r[24] = n.r[15] & 0x1000u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x8026E1CC;
                } else {
                    cur_pc = 0x8026E1C0;
                }
            }
            0x8026E1C0 => {
                cyc += 3;
                n.r[17] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E1D0; return;
                } else {
                    cur_pc = 0x8026E1CC;
                }
            }
            0x8026E1CC => {
                cyc += 2;
                n.r[17] = 0u64;
                n.cycles = cyc; n.pc = 0x8026E1D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e1d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E1D0 => {
                cyc += 14;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[13] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026E208u64;
                n.r[5] = n.r[25];
                n.cycles = cyc; n.pc = 0x8026F644; return;
            }
            0x8026E208 => {
                cyc += 22;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x8B)) as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x1A)) as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[13] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[5] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x90)) as i16 as i64 as u64;
                n.r[16] = n.r[2] & 0xFFu64;
                n.fpu_mtc1(10, n.r[16] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x92)) as i16 as i64 as u64;
                n.r[10] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[17] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[16] as i64) >= 0;
                n.fpu_w(32, 16, 10);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E270; return;
                } else {
                    cur_pc = 0x8026E260;
                }
            }
            0x8026E260 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_s(0, 16, 16, 18);
                n.cycles = cyc; n.pc = 0x8026E270; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e270(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E270 => {
                cyc += 17;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(8, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.fpu_s(2, 6, 16, 8);
                n.r[10] = 0x1u64;
                n.fpu_s(2, 10, 6, 4);
                n.r[9] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_s(36, 18, 10, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x4F000000u64;
                if b_taken {
                    cur_pc = 0x8026E2FC;
                } else {
                    cur_pc = 0x8026E2B4;
                }
            }
            0x8026E2B4 => {
                cyc += 12;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[10] = 0x1u64;
                n.fpu_s(1, 18, 10, 18);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_s(36, 18, 18, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8026E2F4;
                } else {
                    cur_pc = 0x8026E2E4;
                }
            }
            0x8026E2E4 => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(18);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[10] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E30C; return;
                } else {
                    cur_pc = 0x8026E2F4;
                }
            }
            0x8026E2F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E30C; return;
                } else {
                    cur_pc = 0x8026E2FC;
                }
            }
            0x8026E2FC => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(18);
                let b_taken = (n.r[10] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026E2F4; return; }
                    cur_pc = 0x8026E2F4;
                } else {
                    n.cycles = cyc; n.pc = 0x8026E30C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e30c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E30C => {
                cyc += 7;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x8E)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.fpu_ctc1(31, n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.fpu_lwc1(16, (n.r[11] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF8026E328u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x8026E328 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E4CC; return;
                } else {
                    cur_pc = 0x8026E330;
                }
            }
            0x8026E330 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[12] = n.r16(n.r[15] as u32) as u64;
                n.r[8] = n.r[12] & 0x1000u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8026E350;
                } else {
                    cur_pc = 0x8026E344;
                }
            }
            0x8026E344 => {
                cyc += 3;
                n.r[17] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026E354;
                } else {
                    cur_pc = 0x8026E350;
                }
            }
            0x8026E350 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x8026E354;
            }
            0x8026E354 => {
                cyc += 14;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026E38Cu64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x8026F644; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e38c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E38C => {
                cyc += 22;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x8B)) as u64;
                n.r[8] = n.r8((n.r[12] as u32).wrapping_add(0x1A)) as u64;
                n.r[9] = n.r16((n.r[12] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[12] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[25] = n.r16(n.r[13] as u32) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[5] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x90)) as i16 as i64 as u64;
                n.r[16] = n.r[2] & 0xFFu64;
                n.fpu_mtc1(8, n.r[16] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x92)) as i16 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[7] = ((n.r[17] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[16] as i64) >= 0;
                n.fpu_w(32, 6, 8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E3F4; return;
                } else {
                    cur_pc = 0x8026E3E4;
                }
            }
            0x8026E3E4 => {
                cyc += 5;
                n.r[1] = 0x4F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(0, 6, 6, 4);
                n.cycles = cyc; n.pc = 0x8026E3F4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e3f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E3F4 => {
                cyc += 21;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x44C8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_lwc1(16, (n.r[1] as u32).wrapping_sub(0x44CC));
                n.fpu_s(2, 18, 6, 10);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x4048));
                n.r[10] = 0x1u64;
                n.fpu_s(2, 8, 18, 16);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_d(2, 10, 4, 6);
                n.r[9] = n.fpu_cfc1(31);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_d(36, 18, 10, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] == 0u64;
                n.r[1] = 0x41E00000u64;
                if b_taken {
                    cur_pc = 0x8026E494;
                } else {
                    cur_pc = 0x8026E448;
                }
            }
            0x8026E448 => {
                cyc += 13;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.r[10] = 0x1u64;
                n.fpu_d(1, 18, 10, 18);
                n.fpu_ctc1(31, n.r[10] as u32);
                n.fpu_d(36, 18, 18, 0);
                n.r[10] = n.fpu_cfc1(31);
                n.r[1] = n.r[10] & 0x4u64;
                n.r[10] = n.r[10] & 0x78u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8026E48C;
                } else {
                    cur_pc = 0x8026E47C;
                }
            }
            0x8026E47C => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(18);
                n.r[1] = 0xFFFFFFFF80000000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[10] | n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E4A4; return;
                } else {
                    cur_pc = 0x8026E48C;
                }
            }
            0x8026E48C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E4A4; return;
                } else {
                    cur_pc = 0x8026E494;
                }
            }
            0x8026E494 => {
                cyc += 4;
                n.r[10] = n.fpu_mfc1(18);
                let b_taken = (n.r[10] as i64) < 0;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026E48C; return; }
                    cur_pc = 0x8026E48C;
                } else {
                    n.cycles = cyc; n.pc = 0x8026E4A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e4a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E4A4 => {
                cyc += 9;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x8E)) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.r[12] = n.r[14] & n.r[1];
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.fpu_lwc1(16, (n.r[13] as u32).wrapping_add(0x28));
                n.fpu_ctc1(31, n.r[9] as u32);
                n.r[31] = 0xFFFFFFFF8026E4C8u64;
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x18));
                n.cycles = cyc; n.pc = 0x80272ED8; return;
            }
            0x8026E4C8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                cur_pc = 0x8026E4CC;
            }
            0x8026E4CC => {
                cyc += 11;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[15] as u16);
                n.r[9] = n.r16((n.r[24] as u32).wrapping_add(0x10)) as u64;
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0xE)) as u64;
                n.r[8] = n.r[15] & 0xFFFFu64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026DF14; return;
                } else {
                    cur_pc = 0x8026E4F8;
                }
            }
            0x8026E4F8 => {
                cyc += 6;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[1] = 0x20000u64;
                n.r[12] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r[12] & n.r[1];
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8026E520;
                } else {
                    cur_pc = 0x8026E510;
                }
            }
            0x8026E510 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026E518u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274AA4; return;
            }
            0x8026E518 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                if b_taken {
                    cur_pc = 0x8026E52C;
                } else {
                    cur_pc = 0x8026E520;
                }
            }
            0x8026E520 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026E528u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80274B08; return;
            }
            0x8026E528 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x13C), n.r[2] as u32);
                cur_pc = 0x8026E52C;
            }
            0x8026E52C => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x44E8)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (98i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[11] as i64) < (108i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E568; return;
                } else {
                    cur_pc = 0x8026E540;
                }
            }
            0x8026E540 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E568; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026E548; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e548(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E548 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E9D8; return;
                } else {
                    cur_pc = 0x8026E560;
                }
            }
            0x8026E560 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E9D8; return;
                } else {
                    cur_pc = 0x8026E568;
                }
            }
            0x8026E568 => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[9] as u16);
                n.r[10] = n.r16((n.r[15] as u32).wrapping_add(0x10)) as u64;
                n.r[8] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E9D8; return;
                } else {
                    cur_pc = 0x8026E58C;
                }
            }
            0x8026E58C => {
                cyc += 13;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x140), 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF8026E5C0u64;
                n.r[5] = n.r[12];
                n.cycles = cyc; n.pc = 0x8026F004; return;
            }
            0x8026E5C0 => {
                cyc += 6;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[2] as u32);
                n.r[15] = n.r16(n.r[25] as u32) as u64;
                n.r[8] = n.r[15] & 0x80u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E9AC; return;
                } else {
                    cur_pc = 0x8026E5D8;
                }
            }
            0x8026E5D8 => {
                cyc += 3;
                n.r[10] = n.r[15] & 0x800u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E9AC; return;
                } else {
                    cur_pc = 0x8026E5E4;
                }
            }
            0x8026E5E4 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[13] = n.r16((n.r[14] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[9] != n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E7AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026E5F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e5f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E5F8 => {
                cyc += 3;
                n.r[11] = n.r[15] & 0x1000u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8026E610;
                } else {
                    cur_pc = 0x8026E604;
                }
            }
            0x8026E604 => {
                cyc += 3;
                n.r[17] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026E614;
                } else {
                    cur_pc = 0x8026E610;
                }
            }
            0x8026E610 => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x8026E614;
            }
            0x8026E614 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r[24];
                n.r[31] = 0xFFFFFFFF8026E63Cu64;
                n.r[6] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F644; return;
            }
            0x8026E63C => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[14] as u32).wrapping_add(0x8)) as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[19] = n.r[2] & 0xFFu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[5] = n.r[14];
                n.r[31] = 0xFFFFFFFF8026E670u64;
                n.r[6] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F644; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e670(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E670 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[7] = n.r16(n.r[25] as u32) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[10] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[8] = n.r[7] & 0x8u64;
                n.r[7] = n.r[8];
                n.r[13] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[11] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[13] = 0x1u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[17] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[10] = n.r16((n.r[25] as u32).wrapping_add(0x6)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[10] as u32);
                n.r[9] = n.r16((n.r[25] as u32).wrapping_add(0x8)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.r[11] = n.r8((n.r[25] as u32).wrapping_add(0x19)) as u64;
                n.r[1] = 0xFE01u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026E6F0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e6f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E6F0 => {
                cyc += 21;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x47B3)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.multu(n.r[15] as u32, n.r[24] as u32);
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[16] = n.r[2] & 0xFFu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.multu(n.r[19] as u32, n.r[12] as u32);
                n.r[8] = n.lo;
                n.div(n.r[8] as i32, n.r[1] as i32);
                n.r[10] = n.lo;
                let b_taken = (n.r[10] as i64) >= 0;
                n.r[9] = ((n.r[10] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026E74C;
                } else {
                    cur_pc = 0x8026E744;
                }
            }
            0x8026E744 => {
                cyc += 3;
                n.r[1] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[9] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026E74C;
            }
            0x8026E74C => {
                cyc += 18;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                n.r[13] = n.r8((n.r[25] as u32).wrapping_add(0x19)) as u64;
                n.r[1] = 0xFE01u64;
                n.r[11] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x47B3)) as u64;
                n.multu(n.r[15] as u32, n.r[14] as u32);
                n.r[24] = n.lo;
                n.multu(n.r[16] as u32, n.r[24] as u32);
                n.r[12] = n.lo;
                n.div(n.r[12] as i32, n.r[1] as i32);
                n.r[8] = n.lo;
                let b_taken = (n.r[8] as i64) >= 0;
                n.r[10] = ((n.r[8] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E79C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026E794; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e794(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E794 => {
                cyc += 3;
                n.r[1] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[10] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026E79C;
            }
            0x8026E79C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026E7A4u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[10] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x8026E7A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E9AC; return;
                } else {
                    cur_pc = 0x8026E7AC;
                }
            }
            0x8026E7AC => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[9] as u32) as u64;
                n.r[13] = n.r[25] & 0x4u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8026E7F8;
                } else {
                    cur_pc = 0x8026E7C0;
                }
            }
            0x8026E7C0 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x17u64;
                n.divu(n.r[11] as u32, n.r[1] as u32);
                n.r[15] = n.hi;
                n.r[14] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.divu(n.r[14] as u32, n.r[1] as u32);
                n.r[24] = n.lo;
                n.r[1] = if n.r[24] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E9AC; return;
                } else {
                    cur_pc = 0x8026E7F8;
                }
            }
            0x8026E7F8 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[12] as u32) as u64;
                n.r[10] = n.r[8] & 0x1000u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8026E818;
                } else {
                    cur_pc = 0x8026E80C;
                }
            }
            0x8026E80C => {
                cyc += 3;
                n.r[17] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E81C; return;
                } else {
                    cur_pc = 0x8026E818;
                }
            }
            0x8026E818 => {
                cyc += 2;
                n.r[17] = 0u64;
                n.cycles = cyc; n.pc = 0x8026E81C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e81c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E81C => {
                cyc += 10;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r[9];
                n.r[31] = 0xFFFFFFFF8026E844u64;
                n.r[6] = ((n.r[11] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F644; return;
            }
            0x8026E844 => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[14] as u32).wrapping_add(0x8)) as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[19] = n.r[2] & 0xFFu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[5] = n.r[14];
                n.r[31] = 0xFFFFFFFF8026E878u64;
                n.r[6] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F644; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e878(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E878 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[7] = n.r16(n.r[13] as u32) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[15] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[11] = n.r[7] & 0x8u64;
                n.r[7] = n.r[11];
                n.r[12] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[10] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[12] = 0x1u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[10] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[17] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.r[15] = n.r16((n.r[13] as u32).wrapping_add(0x6)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0x8)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[24] as u32);
                n.r[10] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = 0xFE01u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), 0u32);
                n.r[14] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026E8F8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e8f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E8F8 => {
                cyc += 21;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x47B3)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), 0u32);
                n.multu(n.r[8] as u32, n.r[9] as u32);
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[16] = n.r[2] & 0xFFu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[25] = n.lo;
                n.multu(n.r[19] as u32, n.r[25] as u32);
                n.r[11] = n.lo;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[15] = n.lo;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[24] = ((n.r[15] as i32) >> 1) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026E954;
                } else {
                    cur_pc = 0x8026E94C;
                }
            }
            0x8026E94C => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026E954;
            }
            0x8026E954 => {
                cyc += 18;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[24] as u32);
                n.r[12] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = 0xFE01u64;
                n.r[10] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x47B3)) as u64;
                n.multu(n.r[8] as u32, n.r[14] as u32);
                n.r[9] = n.lo;
                n.multu(n.r[16] as u32, n.r[9] as u32);
                n.r[25] = n.lo;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.r[11] = n.lo;
                let b_taken = (n.r[11] as i64) >= 0;
                n.r[15] = ((n.r[11] as i32) >> 1) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E9A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026E99C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026e99c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026E99C => {
                cyc += 3;
                n.r[1] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[1] as i32) >> 1) as i64 as u64;
                cur_pc = 0x8026E9A4;
            }
            0x8026E9A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8026E9ACu64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x8026E9AC => {
                cyc += 11;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[13] as u16);
                n.r[14] = n.r16((n.r[10] as u32).wrapping_add(0x10)) as u64;
                n.r[8] = n.r16((n.r[10] as u32).wrapping_add(0xE)) as u64;
                n.r[12] = n.r[13] & 0xFFFFu64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E58C; return;
                } else {
                    cur_pc = 0x8026E9D8;
                }
            }
            0x8026E9D8 => {
                cyc += 9;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[25] as u32).wrapping_add(0xE)) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[11] as u16);
                n.r[24] = n.r16((n.r[25] as u32).wrapping_add(0x10)) as u64;
                n.r[15] = n.r16((n.r[25] as u32).wrapping_add(0xE)) as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF44; return;
                } else {
                    cur_pc = 0x8026E9FC;
                }
            }
            0x8026E9FC => {
                cyc += 13;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x148), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x140), 0u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[6] = 0u64;
                n.r[31] = 0xFFFFFFFF8026EA30u64;
                n.r[5] = n.r[10];
                n.cycles = cyc; n.pc = 0x8026F004; return;
            }
            0x8026EA30 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[2] as u32);
                n.r[25] = n.r16(n.r[9] as u32) as u64;
                n.r[15] = n.r[25] & 0x800u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026EA48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ea48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026EA48 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[13] = n.r16((n.r[11] as u32).wrapping_add(0x18)) as u64;
                let b_taken = n.r[24] != n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ECE0; return;
                } else {
                    cur_pc = 0x8026EA5C;
                }
            }
            0x8026EA5C => {
                cyc += 3;
                n.r[8] = n.r[25] & 0x4u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8026EAA0;
                } else {
                    cur_pc = 0x8026EA68;
                }
            }
            0x8026EA68 => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x17u64;
                n.divu(n.r[14] as u32, n.r[1] as u32);
                n.r[12] = n.hi;
                n.r[10] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.divu(n.r[10] as u32, n.r[1] as u32);
                n.r[9] = n.lo;
                n.r[1] = if n.r[9] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF18; return;
                } else {
                    cur_pc = 0x8026EAA0;
                }
            }
            0x8026EAA0 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[15] as u32) as u64;
                n.r[24] = n.r[11] & 0x40u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EAEC; return;
                } else {
                    cur_pc = 0x8026EAB4;
                }
            }
            0x8026EAB4 => {
                cyc += 14;
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0xFu64;
                n.divu(n.r[13] as u32, n.r[1] as u32);
                n.r[25] = n.hi;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.divu(n.r[8] as u32, n.r[1] as u32);
                n.r[14] = n.lo;
                n.r[1] = if n.r[14] < 0xBu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF18; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026EAEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026eaec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026EAEC => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[12] as u32) as u64;
                n.r[9] = n.r[10] & 0x1000u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8026EB0C;
                } else {
                    cur_pc = 0x8026EB00;
                }
            }
            0x8026EB00 => {
                cyc += 3;
                n.r[17] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026EB10;
                } else {
                    cur_pc = 0x8026EB0C;
                }
            }
            0x8026EB0C => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x8026EB10;
            }
            0x8026EB10 => {
                cyc += 10;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r[15];
                n.r[31] = 0xFFFFFFFF8026EB38u64;
                n.r[6] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F644; return;
            }
            0x8026EB38 => {
                cyc += 13;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x8)) as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[19] = n.r[2] & 0xFFu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[5] = n.r[8];
                n.r[31] = 0xFFFFFFFF8026EB6Cu64;
                n.r[6] = ((n.r[15] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F644; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026eb6c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026EB6C => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[7] = n.r16(n.r[24] as u32) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[25] = n.r16((n.r[24] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[13] = n.r[7] & 0x8u64;
                n.r[7] = n.r[13];
                n.r[12] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.r[10] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[25] = 0x1u64;
                n.r[1] = 0xFE01u64;
                n.r[8] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[17] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[15] as u32);
                n.r[11] = n.r16((n.r[24] as u32).wrapping_add(0x6)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0x8)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[25] as u32);
                n.r[16] = n.r[2] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[14] = n.r8((n.r[24] as u32).wrapping_add(0x19)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[9] as u32) as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x8026EBEC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ebec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026EBEC => {
                cyc += 33;
                n.r[15] = n.r8((n.r[24] as u32).wrapping_add(0x19)) as u64;
                n.r[11] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[25] as u32);
                n.r[14] = n.r8((n.r[24] as u32).wrapping_add(0x19)) as u64;
                n.r[12] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[9] as u32).wrapping_add(0x2)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[8] as u32);
                n.r[11] = n.r8((n.r[24] as u32).wrapping_add(0x19)) as u64;
                n.r[13] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x3)) as u64;
                n.multu(n.r[15] as u32, n.r[14] as u32);
                n.r[12] = n.lo;
                n.multu(n.r[19] as u32, n.r[12] as u32);
                n.r[9] = n.lo;
                n.div(n.r[9] as i32, n.r[1] as i32);
                n.r[8] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                n.r[11] = n.r8((n.r[24] as u32).wrapping_add(0x19)) as u64;
                n.r[13] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8026EC6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ec6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026EC6C => {
                cyc += 27;
                n.r[12] = n.r8((n.r[24] as u32).wrapping_add(0x19)) as u64;
                n.r[9] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[8] as u32).wrapping_add(0x5)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[11] as u32);
                n.r[13] = n.r8((n.r[24] as u32).wrapping_add(0x19)) as u64;
                n.r[25] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[14] as u32).wrapping_add(0x6)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                n.r[9] = n.r8((n.r[24] as u32).wrapping_add(0x19)) as u64;
                n.r[8] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[11] as u32).wrapping_add(0x7)) as u64;
                n.multu(n.r[15] as u32, n.r[13] as u32);
                n.r[25] = n.lo;
                n.multu(n.r[16] as u32, n.r[25] as u32);
                n.r[14] = n.lo;
                n.div(n.r[14] as i32, n.r[1] as i32);
                n.r[12] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.r[31] = 0xFFFFFFFF8026ECD8u64;
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x8026ECD8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF18; return;
                } else {
                    cur_pc = 0x8026ECE0;
                }
            }
            0x8026ECE0 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[24] as u32) as u64;
                n.r[8] = n.r[9] & 0x4u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026ED2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026ECF4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ecf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026ECF4 => {
                cyc += 14;
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0x17u64;
                n.divu(n.r[10] as u32, n.r[1] as u32);
                n.r[11] = n.hi;
                n.r[15] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0x3Cu64;
                n.divu(n.r[15] as u32, n.r[1] as u32);
                n.r[13] = n.lo;
                n.r[1] = if n.r[13] < 0x10u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EF18; return;
                } else {
                    cur_pc = 0x8026ED2C;
                }
            }
            0x8026ED2C => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[25] as u32) as u64;
                n.r[12] = n.r[14] & 0x1000u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8026ED4C;
                } else {
                    cur_pc = 0x8026ED40;
                }
            }
            0x8026ED40 => {
                cyc += 3;
                n.r[17] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r32((n.r[17] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026ED50;
                } else {
                    cur_pc = 0x8026ED4C;
                }
            }
            0x8026ED4C => {
                cyc += 2;
                n.r[17] = 0u64;
                cur_pc = 0x8026ED50;
            }
            0x8026ED50 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[24] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r[24];
                n.r[31] = 0xFFFFFFFF8026ED78u64;
                n.r[6] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F644; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ed78(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026ED78 => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[15] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x44D0)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[15] as u32).wrapping_add(0x8)) as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[19] = n.r[2] & 0xFFu64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[5] = n.r[15];
                n.r[31] = 0xFFFFFFFF8026EDACu64;
                n.r[6] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F644; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026edac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026EDAC => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x148)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x136)) as u64;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x134)) as u64;
                n.r[7] = n.r16(n.r[8] as u32) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                n.r[11] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[10] = n.r[7] & 0x8u64;
                n.r[7] = n.r[10];
                n.r[25] = ((n.r[11] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[25] as u32);
                n.r[14] = n.r16((n.r[8] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFE01u64;
                n.r[15] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[17] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x6)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x47B0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.r[10] = n.r16((n.r[8] as u32).wrapping_add(0x8)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[11] as u32);
                n.r[16] = n.r[2] & 0xFFu64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[10] as u32);
                n.r[13] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[12] as u32) as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8026EE2C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ee2c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026EE2C => {
                cyc += 33;
                n.r[24] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[9] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x1)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44E0)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.r[13] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[25] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u32);
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[11] as u32).wrapping_add(0x3)) as u64;
                n.multu(n.r[24] as u32, n.r[13] as u32);
                n.r[25] = n.lo;
                n.multu(n.r[19] as u32, n.r[25] as u32);
                n.r[12] = n.lo;
                n.div(n.r[12] as i32, n.r[1] as i32);
                n.r[15] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[15] as u32);
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[11] as u32).wrapping_add(0x4)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x8026EEAC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026eeac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026EEAC => {
                cyc += 27;
                n.r[25] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[12] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[15] as u32).wrapping_add(0x5)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[9] as u32);
                n.r[10] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[11] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[13] as u32).wrapping_add(0x6)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[25] as u32);
                n.r[12] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                n.r[15] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[9] as u32).wrapping_add(0x7)) as u64;
                n.multu(n.r[24] as u32, n.r[10] as u32);
                n.r[11] = n.lo;
                n.multu(n.r[16] as u32, n.r[11] as u32);
                n.r[13] = n.lo;
                n.div(n.r[13] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                n.r[31] = 0xFFFFFFFF8026EF18u64;
                n.cycles = cyc; n.pc = 0x80259DC8; return;
            }
            0x8026EF18 => {
                cyc += 11;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x138)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x138), n.r[12] as u16);
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x10)) as u64;
                n.r[9] = n.r16((n.r[14] as u32).wrapping_add(0xE)) as u64;
                n.r[15] = n.r[12] & 0xFFFFu64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026E9FC; return;
                } else {
                    cur_pc = 0x8026EF44;
                }
            }
            0x8026EF44 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026EF50u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x154)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80259BD4; return;
            }
            0x8026EF50 => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x13C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026EF54; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ef54(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026EF54 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[19] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026EF70 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = n.r32((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0x80u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x8026EFEC;
                } else {
                    cur_pc = 0x8026EF90;
                }
            }
            0x8026EF90 => {
                cyc += 6;
                n.r[25] = n.r16((n.r[14] as u32).wrapping_add(0xE)) as u64;
                n.r[5] = n.r16((n.r[14] as u32).wrapping_add(0x10)) as u64;
                n.r[7] = 0x100u64;
                n.r[4] = n.r[25];
                n.r[31] = 0xFFFFFFFF8026EFA8u64;
                n.r[6] = ((n.r[25] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F8A8; return;
            }
            0x8026EFA8 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44FC), n.r[2] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44FC)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44FA), 0u64 as u16);
                n.r[11] = n.r16((n.r[10] as u32).wrapping_add(0xE)) as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[9] != n.r[11];
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8026EFDC;
                } else {
                    cur_pc = 0x8026EFD4;
                }
            }
            0x8026EFD4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E2), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EFF4; return;
                } else {
                    cur_pc = 0x8026EFDC;
                }
            }
            0x8026EFDC => {
                cyc += 4;
                n.r[12] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E2), n.r[12] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026EFF4; return;
                } else {
                    cur_pc = 0x8026EFEC;
                }
            }
            0x8026EFEC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E2), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x8026EFF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026eff4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026EFF4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026F004 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[5] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[6] as u32);
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                let b_taken = n.r[8] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x8026F050;
                } else {
                    cur_pc = 0x8026F044;
                }
            }
            0x8026F044 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x3B), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x8026F054;
                } else {
                    cur_pc = 0x8026F050;
                }
            }
            0x8026F050 => {
                cyc += 2;
                n.w8((n.r[29] as u32).wrapping_add(0x3B), 0u64 as u8);
                cur_pc = 0x8026F054;
            }
            0x8026F054 => {
                cyc += 17;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[11] = n.r32((n.r[10] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[11] as u32);
                n.r[12] = n.r32((n.r[10] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x7368)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBB48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.w16(n.r[24] as u32, n.r[15] as u16);
                n.r[16] = n.r16((n.r[16] as u32).wrapping_sub(0x44E2)) as i16 as i64 as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F0B0; return;
                } else {
                    cur_pc = 0x8026F098;
                }
            }
            0x8026F098 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F0CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F0A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f0a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F0A0 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    cur_pc = 0x8026F100;
                } else {
                    cur_pc = 0x8026F0A8;
                }
            }
            0x8026F0A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F5CC; return;
                } else {
                    cur_pc = 0x8026F0B0;
                }
            }
            0x8026F0B0 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8026F0C4;
                } else {
                    cur_pc = 0x8026F0BC;
                }
            }
            0x8026F0BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F630; return;
                } else {
                    cur_pc = 0x8026F0C4;
                }
            }
            0x8026F0C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F630; return;
                } else {
                    cur_pc = 0x8026F0CC;
                }
            }
            0x8026F0CC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F5CC; return;
                } else {
                    cur_pc = 0x8026F0E0;
                }
            }
            0x8026F0E0 => {
                cyc += 8;
                n.r[9] = 0x2u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80310000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E2), n.r[9] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4500), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F5CC; return;
                } else {
                    cur_pc = 0x8026F100;
                }
            }
            0x8026F100 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44FC)) as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F134; return;
                } else {
                    cur_pc = 0x8026F118;
                }
            }
            0x8026F118 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F12C; return;
                } else {
                    cur_pc = 0x8026F124;
                }
            }
            0x8026F124 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F630; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F12C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f12c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F12C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F630; return;
                } else {
                    cur_pc = 0x8026F134;
                }
            }
            0x8026F134 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44FC)) as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x46)) as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F5CC; return;
                } else {
                    cur_pc = 0x8026F14C;
                }
            }
            0x8026F14C => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x4500)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[8] < 0x5u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F25C; return;
                } else {
                    cur_pc = 0x8026F16C;
                }
            }
            0x8026F16C => {
                cyc += 9;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x44FA)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4500), n.r[24] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44FA), n.r[11] as u16);
                if b_taken {
                    cur_pc = 0x8026F1AC;
                } else {
                    cur_pc = 0x8026F190;
                }
            }
            0x8026F190 => {
                cyc += 7;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r[11] & 0xFFFFu64;
                n.r[14] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16(n.r[15] as u32) as u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F1C4; return;
                } else {
                    cur_pc = 0x8026F1AC;
                }
            }
            0x8026F1AC => {
                cyc += 7;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44FA)) as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r8(n.r[9] as u32) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x8026F1C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f1c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F1C4 => {
                cyc += 8;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.r[13] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x7370)) as u64;
                let b_taken = n.r[12] != n.r[14];
                if b_taken {
                    cur_pc = 0x8026F200;
                } else {
                    cur_pc = 0x8026F1E4;
                }
            }
            0x8026F1E4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x91u64;
                n.r[31] = 0xFFFFFFFF8026F1F8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026F1F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8026F25C;
                } else {
                    cur_pc = 0x8026F200;
                }
            }
            0x8026F200 => {
                cyc += 8;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.r[25] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x736C)) as u64;
                let b_taken = n.r[8] == n.r[24];
                if b_taken {
                    cur_pc = 0x8026F25C;
                } else {
                    cur_pc = 0x8026F220;
                }
            }
            0x8026F220 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x7368)) as u64;
                let b_taken = n.r[9] == n.r[24];
                if b_taken {
                    cur_pc = 0x8026F25C;
                } else {
                    cur_pc = 0x8026F234;
                }
            }
            0x8026F234 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x7374)) as u64;
                let b_taken = n.r[10] == n.r[24];
                if b_taken {
                    cur_pc = 0x8026F25C;
                } else {
                    cur_pc = 0x8026F248;
                }
            }
            0x8026F248 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x22u64;
                n.r[31] = 0xFFFFFFFF8026F25Cu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026F25C => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F29C; return;
                } else {
                    cur_pc = 0x8026F268;
                }
            }
            0x8026F268 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F2C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F274; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f274(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F274 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFBE10)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFBE08)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBDDC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026F294u64;
                n.r[7] = 0x46u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026F294 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8026F2C8;
                } else {
                    cur_pc = 0x8026F29C;
                }
            }
            0x8026F29C => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8026F2C8;
                } else {
                    cur_pc = 0x8026F2A8;
                }
            }
            0x8026F2A8 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFBE54)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFBE4C)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBE20)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026F2C8u64;
                n.r[7] = 0x46u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026F2C8 => {
                cyc += 4;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), 0u32);
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F360; return;
                } else {
                    cur_pc = 0x8026F2D8;
                }
            }
            0x8026F2D8 => {
                cyc += 9;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[9] as u32).wrapping_sub(0x7368)) as u64;
                n.r[10] = n.r16(n.r[25] as u32) as u64;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F3E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F2FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f2fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F2FC => {
                cyc += 23;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[12] as u32) as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44B8), n.r[14] as u16);
                n.r[12] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[14] as u32) as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x7368)) as u64;
                let b_taken = n.r[10] != n.r[13];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026F2FC; return; }
                    cur_pc = 0x8026F2FC;
                } else {
                    cur_pc = 0x8026F358;
                }
            }
            0x8026F358 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F3E4; return;
                } else {
                    cur_pc = 0x8026F360;
                }
            }
            0x8026F360 => {
                cyc += 11;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[11] as u32) as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x7368)) as u64;
                let b_taken = n.r[25] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F3E4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F38C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f38c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F38C => {
                cyc += 22;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[13] as u32) as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44B8), n.r[15] as u16);
                n.r[10] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[10] as u32) as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x7368)) as u64;
                let b_taken = n.r[12] != n.r[15];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026F38C; return; }
                    cur_pc = 0x8026F38C;
                } else {
                    cur_pc = 0x8026F3E4;
                }
            }
            0x8026F3E4 => {
                cyc += 23;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44FA)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x7368)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[12] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44B8), n.r[24] as u16);
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x44B8)) as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x7368)) as u64;
                let b_taken = n.r[10] != n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F4E8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F440; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f440(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F440 => {
                cyc += 7;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[6] = n.r16((n.r[6] as u32).wrapping_sub(0x44FC)) as u64;
                n.r[7] = 0x100u64;
                n.r[4] = n.r16((n.r[9] as u32).wrapping_add(0xE)) as u64;
                n.r[31] = 0xFFFFFFFF8026F45Cu64;
                n.r[5] = n.r16((n.r[9] as u32).wrapping_add(0x10)) as u64;
                n.cycles = cyc; n.pc = 0x8026F8A8; return;
            }
            0x8026F45C => {
                cyc += 6;
                n.w16((n.r[29] as u32).wrapping_add(0x26), n.r[2] as u16);
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44FC)) as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as u64;
                let b_taken = n.r[11] != n.r[24];
                if b_taken {
                    cur_pc = 0x8026F4BC;
                } else {
                    cur_pc = 0x8026F474;
                }
            }
            0x8026F474 => {
                cyc += 8;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44E2), 0u64 as u16);
                n.r[14] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0x400000u64;
                n.r[13] = n.r[14] & n.r[1];
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8026F4DC;
                } else {
                    cur_pc = 0x8026F494;
                }
            }
            0x8026F494 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x44E4)) as i16 as i64 as u64;
                n.r[1] = 0x2u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026F4DC;
                } else {
                    cur_pc = 0x8026F4A8;
                }
            }
            0x8026F4A8 => {
                cyc += 5;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4504), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8026F4DC;
                } else {
                    cur_pc = 0x8026F4BC;
                }
            }
            0x8026F4BC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x23u64;
                n.r[31] = 0xFFFFFFFF8026F4D0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x8026F4D0 => {
                cyc += 4;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44FC), n.r[10] as u16);
                cur_pc = 0x8026F4DC;
            }
            0x8026F4DC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44FA), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F5A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F4E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f4e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F4E8 => {
                cyc += 16;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x44FA)) as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x7368)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[24] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44B8), n.r[11] as u16);
                n.r[13] = n.r16(n.r[14] as u32) as u64;
                n.r[12] = n.r[13] & 0x4000u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F5A0; return;
                } else {
                    cur_pc = 0x8026F528;
                }
            }
            0x8026F528 => {
                cyc += 8;
                n.r[15] = 0xFFFFFFFF80310000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[1] = 0xAu64;
                n.divu(n.r[15] as u32, n.r[1] as u32);
                n.r[10] = n.hi;
                n.r[1] = if n.r[10] < 0x6u64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F5A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F548; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f548(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F548 => {
                cyc += 23;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x44FA)) as u64;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[8] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x7364)) as u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x44FA)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[25] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x7368)) as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44B8), n.r[24] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x44B6), n.r[12] as u16);
                cur_pc = 0x8026F5A0;
            }
            0x8026F5A0 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8026F5B8;
                } else {
                    cur_pc = 0x8026F5AC;
                }
            }
            0x8026F5AC => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBB48)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F630; return;
                } else {
                    cur_pc = 0x8026F5B8;
                }
            }
            0x8026F5B8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF8026F5C4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBB48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B558; return;
            }
            0x8026F5C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F630; return;
                } else {
                    cur_pc = 0x8026F5CC;
                }
            }
            0x8026F5CC => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[9] as u32) as u64;
                n.r[24] = n.r[11] & 0x100u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F5EC; return;
                } else {
                    cur_pc = 0x8026F5E0;
                }
            }
            0x8026F5E0 => {
                cyc += 3;
                n.r[25] = n.r[11] & 0x200u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F618; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F5EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f5ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F5EC => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8026F604;
                } else {
                    cur_pc = 0x8026F5F8;
                }
            }
            0x8026F5F8 => {
                cyc += 3;
                n.r[2] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBB48)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026F630;
                } else {
                    cur_pc = 0x8026F604;
                }
            }
            0x8026F604 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF8026F610u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBB48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B558; return;
            }
            0x8026F610 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8026F630;
                } else {
                    cur_pc = 0x8026F618;
                }
            }
            0x8026F618 => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x4B)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x8026F62C;
                } else {
                    cur_pc = 0x8026F624;
                }
            }
            0x8026F624 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x8026F630;
                } else {
                    cur_pc = 0x8026F62C;
                }
            }
            0x8026F62C => {
                cyc += 2;
                n.r[2] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                cur_pc = 0x8026F630;
            }
            0x8026F630 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026F644 => {
                cyc += 6;
                n.r[14] = n.r16(n.r[5] as u32) as u64;
                n.r[6] = ((n.r[6] as u32) << 16) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as i32) >> 16) as i64 as u64;
                n.r[15] = n.r[14] & 0x1000u64;
                let b_taken = n.r[15] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F820; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F65C; return;
                }
            }
            0x8026F658 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F65C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f65c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F65C => {
                cyc += 2;
                let b_taken = (n.r[6] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8026F66C;
                } else {
                    cur_pc = 0x8026F664;
                }
            }
            0x8026F664 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[6];
                if b_taken {
                    cur_pc = 0x8026F670;
                } else {
                    cur_pc = 0x8026F66C;
                }
            }
            0x8026F66C => {
                cyc += 2;
                n.r[9] = (0u32.wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8026F670;
            }
            0x8026F670 => {
                cyc += 10;
                n.r[25] = n.r16((n.r[4] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0x3u64;
                n.r[24] = ((n.r[9] as u32) << 9) as i32 as i64 as u64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.r[14] = n.lo;
                n.r[25] = 0x200u64;
                n.div(n.r[24] as i32, n.r[14] as i32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x8026F69C;
                } else {
                    cur_pc = 0x8026F698;
                }
            }
            0x8026F698 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026F698); return;
            }
            0x8026F69C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[14] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8026F6B4;
                } else {
                    cur_pc = 0x8026F6A8;
                }
            }
            0x8026F6A8 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026F6B4;
                } else {
                    cur_pc = 0x8026F6B0;
                }
            }
            0x8026F6B0 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026F6B0); return;
            }
            0x8026F6B4 => {
                cyc += 5;
                n.r[15] = n.lo;
                n.r[24] = ((n.r[25] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F6D0; return;
                } else {
                    cur_pc = 0x8026F6C8;
                }
            }
            0x8026F6C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F730; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F6D0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f6d0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F6D0 => {
                cyc += 2;
                let b_taken = (n.r[6] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8026F6E0;
                } else {
                    cur_pc = 0x8026F6D8;
                }
            }
            0x8026F6D8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r[6];
                if b_taken {
                    cur_pc = 0x8026F6E4;
                } else {
                    cur_pc = 0x8026F6E0;
                }
            }
            0x8026F6E0 => {
                cyc += 2;
                n.r[10] = (0u32.wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8026F6E4;
            }
            0x8026F6E4 => {
                cyc += 12;
                n.r[25] = n.r16((n.r[4] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0x3u64;
                n.r[14] = ((n.r[10] as u32) << 9) as i32 as i64 as u64;
                n.div(n.r[25] as i32, n.r[1] as i32);
                n.r[15] = n.lo;
                n.r[25] = 0x200u64;
                n.div(n.r[14] as i32, n.r[15] as i32);
                n.r[24] = n.lo;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8026F718;
                } else {
                    cur_pc = 0x8026F714;
                }
            }
            0x8026F714 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026F714); return;
            }
            0x8026F718 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8026F730;
                } else {
                    cur_pc = 0x8026F724;
                }
            }
            0x8026F724 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026F730;
                } else {
                    cur_pc = 0x8026F72C;
                }
            }
            0x8026F72C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026F72C); return;
            }
            0x8026F730 => {
                cyc += 2;
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F740; return;
                } else {
                    cur_pc = 0x8026F738;
                }
            }
            0x8026F738 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[7] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F818; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F740; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f740(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F740 => {
                cyc += 2;
                let b_taken = (n.r[6] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8026F750;
                } else {
                    cur_pc = 0x8026F748;
                }
            }
            0x8026F748 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = n.r[6];
                if b_taken {
                    cur_pc = 0x8026F754;
                } else {
                    cur_pc = 0x8026F750;
                }
            }
            0x8026F750 => {
                cyc += 2;
                n.r[12] = (0u32.wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8026F754;
            }
            0x8026F754 => {
                cyc += 10;
                n.r[15] = n.r16((n.r[4] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0x3u64;
                n.r[14] = ((n.r[12] as u32) << 9) as i32 as i64 as u64;
                n.div(n.r[15] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.r[15] = 0x200u64;
                n.div(n.r[14] as i32, n.r[25] as i32);
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8026F780;
                } else {
                    cur_pc = 0x8026F77C;
                }
            }
            0x8026F77C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026F77C); return;
            }
            0x8026F780 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[25] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8026F798;
                } else {
                    cur_pc = 0x8026F78C;
                }
            }
            0x8026F78C => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026F798;
                } else {
                    cur_pc = 0x8026F794;
                }
            }
            0x8026F794 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026F794); return;
            }
            0x8026F798 => {
                cyc += 5;
                n.r[24] = n.lo;
                n.r[14] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (256i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F7B4; return;
                } else {
                    cur_pc = 0x8026F7AC;
                }
            }
            0x8026F7AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F814; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F7B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f7b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F7B4 => {
                cyc += 2;
                let b_taken = (n.r[6] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8026F7C4;
                } else {
                    cur_pc = 0x8026F7BC;
                }
            }
            0x8026F7BC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[13] = n.r[6];
                if b_taken {
                    cur_pc = 0x8026F7C8;
                } else {
                    cur_pc = 0x8026F7C4;
                }
            }
            0x8026F7C4 => {
                cyc += 2;
                n.r[13] = (0u32.wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8026F7C8;
            }
            0x8026F7C8 => {
                cyc += 12;
                n.r[15] = n.r16((n.r[4] as u32).wrapping_add(0x2)) as u64;
                n.r[1] = 0x3u64;
                n.r[25] = ((n.r[13] as u32) << 9) as i32 as i64 as u64;
                n.div(n.r[15] as i32, n.r[1] as i32);
                n.r[24] = n.lo;
                n.r[15] = 0x200u64;
                n.div(n.r[25] as i32, n.r[24] as i32);
                n.r[14] = n.lo;
                n.r[11] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x8026F7FC;
                } else {
                    cur_pc = 0x8026F7F8;
                }
            }
            0x8026F7F8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026F7F8); return;
            }
            0x8026F7FC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[24] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8026F814;
                } else {
                    cur_pc = 0x8026F808;
                }
            }
            0x8026F808 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026F814;
                } else {
                    cur_pc = 0x8026F810;
                }
            }
            0x8026F810 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026F810); return;
            }
            0x8026F814 => {
                cyc += 2;
                n.r[7] = n.r[11];
                cur_pc = 0x8026F818;
            }
            0x8026F818 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r[7] & 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F824; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F820; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f820(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F820 => {
                cyc += 2;
                n.r[2] = 0xFFu64;
                cur_pc = 0x8026F824;
            }
            0x8026F824 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026F82C => {
                cyc += 2;
                n.r[5] = n.r[5] & 0xFFFFu64;
                cur_pc = 0x8026F830;
            }
            0x8026F830 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFFFu64;
                n.r[6] = n.r[6] & 0xFFFFu64;
                n.r[1] = if (n.r[15] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8026F89C;
                } else {
                    cur_pc = 0x8026F854;
                }
            }
            0x8026F854 => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[9] as u32) as u64;
                n.r[11] = n.r[10] & n.r[6];
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8026F888;
                } else {
                    cur_pc = 0x8026F880;
                }
            }
            0x8026F880 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r16((n.r[29] as u32).wrapping_add(0x6)) as u64;
                if b_taken {
                    cur_pc = 0x8026F8A0;
                } else {
                    cur_pc = 0x8026F888;
                }
            }
            0x8026F888 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026F854; return; }
                    cur_pc = 0x8026F854;
                } else {
                    cur_pc = 0x8026F89C;
                }
            }
            0x8026F89C => {
                cyc += 2;
                n.r[2] = n.r[5];
                cur_pc = 0x8026F8A0;
            }
            0x8026F8A0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026F8A8 => {
                cyc += 2;
                n.r[6] = n.r[6] & 0xFFFFu64;
                n.cycles = cyc; n.pc = 0x8026F8AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f8ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F8AC => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & 0xFFFFu64;
                n.r[5] = n.r[5] & 0xFFFFu64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[7] = n.r[7] & 0xFFFFu64;
                if b_taken {
                    cur_pc = 0x8026F920;
                } else {
                    cur_pc = 0x8026F8D4;
                }
            }
            0x8026F8D4 => {
                cyc += 11;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x44F0)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r16(n.r[10] as u32) as u64;
                n.r[12] = n.r[11] & n.r[7];
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8026F908;
                } else {
                    cur_pc = 0x8026F900;
                }
            }
            0x8026F900 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = n.r16((n.r[29] as u32).wrapping_add(0x6)) as u64;
                if b_taken {
                    cur_pc = 0x8026F924;
                } else {
                    cur_pc = 0x8026F908;
                }
            }
            0x8026F908 => {
                cyc += 6;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8026F8D4; return; }
                    cur_pc = 0x8026F8D4;
                } else {
                    cur_pc = 0x8026F920;
                }
            }
            0x8026F920 => {
                cyc += 2;
                n.r[2] = n.r[6];
                cur_pc = 0x8026F924;
            }
            0x8026F924 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026F92C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F970; return;
                } else {
                    cur_pc = 0x8026F948;
                }
            }
            0x8026F948 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F970; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026F950; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026f950(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026F950 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFBE94)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFBE90)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBE64)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026F970u64;
                n.r[7] = 0x8DEu64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026F970 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x8026F990;
                } else {
                    cur_pc = 0x8026F980;
                }
            }
            0x8026F980 => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8026F990;
                } else {
                    cur_pc = 0x8026F988;
                }
            }
            0x8026F988 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0xFFFFFFFFFFFFFFFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FA28; return;
                } else {
                    cur_pc = 0x8026F990;
                }
            }
            0x8026F990 => {
                cyc += 9;
                n.r[8] = 0x0u64;
                n.r[9] = 0x0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[8] as u32);
                n.r[4] = 0x0u64;
                n.r[5] = 0x1u64;
                n.r[6] = 0x0u64;
                n.r[31] = 0xFFFFFFFF8026F9B4u64;
                n.r[7] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802D4BF4; return;
            }
            0x8026F9B4 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[12] = n.r[2] & n.r[10];
                let b_taken = n.r[12] != 0u64;
                n.r[13] = n.r[3] & n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FA1C; return;
                } else {
                    cur_pc = 0x8026F9C8;
                }
            }
            0x8026F9C8 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FA1C; return;
                } else {
                    cur_pc = 0x8026F9D0;
                }
            }
            0x8026F9D0 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[25] < 0x1u64 { 1 } else { 0 };
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.r[6] = n.r[24];
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.r[7] = n.r[25];
                n.r[31] = 0xFFFFFFFF8026FA00u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4BF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026fa00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FA00 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = n.r[2] & n.r[8];
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[3] & n.r[9];
                if b_taken {
                    cur_pc = 0x8026FA1C;
                } else {
                    cur_pc = 0x8026FA14;
                }
            }
            0x8026FA14 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026F9D0; return;
                } else {
                    cur_pc = 0x8026FA1C;
                }
            }
            0x8026FA1C => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[2] = n.r[13];
                cur_pc = 0x8026FA28;
            }
            0x8026FA28 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026FA38 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBE9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026FA60u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x7684)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8026FA60 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FAC4; return;
                } else {
                    cur_pc = 0x8026FA70;
                }
            }
            0x8026FA70 => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x66CC)) as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x7684)) as i32 as i64 as u64;
                let b_taken = n.r[25] != n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FAA4; return;
                } else {
                    cur_pc = 0x8026FA9C;
                }
            }
            0x8026FA9C => {
                cyc += 3;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0x1A)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x8026FAA4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026faa4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FAA4 => {
                cyc += 5;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (7i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x8026FAC4;
                } else {
                    cur_pc = 0x8026FAB8;
                }
            }
            0x8026FAB8 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FA70; return;
                } else {
                    cur_pc = 0x8026FAC4;
                }
            }
            0x8026FAC4 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8026FAE0;
                } else {
                    cur_pc = 0x8026FAD0;
                }
            }
            0x8026FAD0 => {
                cyc += 5;
                n.r[14] = 0x1Au64;
                n.r[24] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[24] as u32);
                cur_pc = 0x8026FAE0;
            }
            0x8026FAE0 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8026FB10;
                } else {
                    cur_pc = 0x8026FAEC;
                }
            }
            0x8026FAEC => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF9934)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(0xFFFFFFED)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[11] as u32);
                cur_pc = 0x8026FB10;
            }
            0x8026FB10 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FB3C; return;
                } else {
                    cur_pc = 0x8026FB1C;
                }
            }
            0x8026FB1C => {
                cyc += 9;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x66D0)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8026FB3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026fb3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FB3C => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026FB50 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x8000u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8026FB74;
                } else {
                    cur_pc = 0x8026FB60;
                }
            }
            0x8026FB60 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x44DC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x44F0), n.r[24] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026FB74 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = n.r[25] & 0x800u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8026FB98;
                } else {
                    cur_pc = 0x8026FB84;
                }
            }
            0x8026FB84 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_sub(0x44F0), n.r[9] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026FB98 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x44F0), n.r[10] as u32);
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026FBB0 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                cur_pc = 0x8026FBBC;
            }
            0x8026FBBC => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x1470), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.w16((n.r[1] as u32).wrapping_sub(0x1584), 0u64 as u16);
                let b_taken = n.r[14] != 0u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FBF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026FBE4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026fbe4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FBE4 => {
                cyc += 3;
                n.r[1] = 0x40u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x8026FC10;
                } else {
                    cur_pc = 0x8026FBF0;
                }
            }
            0x8026FBF0 => {
                cyc += 9;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFBBB0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFFBBB0)) as i32 as i64 as u64;
                n.w16(n.r[24] as u32, 0u64 as u16);
                n.r[8] = n.r16(n.r[25] as u32) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x412C), n.r[8] as u32);
                cur_pc = 0x8026FC10;
            }
            0x8026FC10 => {
                cyc += 14;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4128), n.r[9] as u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x4120), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_lwc1(4, (n.r[1] as u32).wrapping_sub(0x4040));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_swc1(4, (n.r[1] as u32).wrapping_sub(0x4124));
                let b_taken = n.r[10] == n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FE38; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026FC48; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026fc48(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FC48 => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x1470)) as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[12] as u32) as i16 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w16(n.r[25] as u32, n.r[13] as u16);
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x1470)) as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[8] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[15] as u32).wrapping_add(0x2), n.r[9] as u16);
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x1470)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026FCC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026fcc8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FCC8 => {
                cyc += 25;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[11] as u32).wrapping_add(0x4), n.r[24] as u16);
                n.r[12] = n.r16((n.r[12] as u32).wrapping_sub(0x1470)) as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32) << 4) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x6), 0u64 as u8);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF803C0000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_sub(0x18F0)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[8] = ((n.r[13] as i32) >> 5) as i64 as u64;
                n.div(n.r[25] as i32, n.r[8] as i32);
                n.r[24] = n.lo;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_sub(0x18EC)) as i16 as i64 as u64;
                n.r[10] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[9] = 0xFFFFFFFF803C0000u64;
                n.multu(n.r[24] as u32, n.r[11] as u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x18F4)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x8026FD30;
                } else {
                    cur_pc = 0x8026FD2C;
                }
            }
            0x8026FD2C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026FD2C); return;
            }
            0x8026FD30 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FD48; return;
                } else {
                    cur_pc = 0x8026FD3C;
                }
            }
            0x8026FD3C => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FD48; return;
                } else {
                    cur_pc = 0x8026FD44;
                }
            }
            0x8026FD44 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026FD44); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026fd48(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FD48 => {
                cyc += 14;
                n.r[15] = ((n.r[9] as i32) >> 5) as i64 as u64;
                n.r[12] = n.lo;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_sub(0x1470)) as u64;
                n.div(n.r[10] as i32, n.r[15] as i32);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[11] = ((n.r[24] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = n.lo;
                n.r[25] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8026FD84;
                } else {
                    cur_pc = 0x8026FD80;
                }
            }
            0x8026FD80 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026FD80); return;
            }
            0x8026FD84 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8026FD9C;
                } else {
                    cur_pc = 0x8026FD90;
                }
            }
            0x8026FD90 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026FD9C;
                } else {
                    cur_pc = 0x8026FD98;
                }
            }
            0x8026FD98 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026FD98); return;
            }
            0x8026FD9C => {
                cyc += 15;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[14] as u32).wrapping_add(0x7), n.r[25] as u8);
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x1470)) as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[9] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF99C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026FDD8u64;
                n.r[6] = 0x40u64;
                n.cycles = cyc; n.pc = 0x8026A5CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026fdd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FDD8 => {
                cyc += 13;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x1470)) as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF99C0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8026FE0Cu64;
                n.r[6] = 0x40u64;
                n.cycles = cyc; n.pc = 0x8026A5CC; return;
            }
            0x8026FE0C => {
                cyc += 11;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x1470)) as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x6)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[14] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[10] != n.r[9];
                n.w16((n.r[1] as u32).wrapping_sub(0x1470), n.r[11] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FC48; return;
                } else {
                    cur_pc = 0x8026FE38;
                }
            }
            0x8026FE38 => {
                cyc += 13;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x1470)) as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F90)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F90), n.r[24] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026FE6C => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32) << 4) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[2] = n.r8((n.r[24] as u32).wrapping_add(0x6)) as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026fe8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FE8C => {
                cyc += 14;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[4] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = 0x1u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x6), n.r[14] as u8);
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x1584)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w16((n.r[1] as u32).wrapping_sub(0x1584), n.r[9] as u16);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8026FEC4 => {
                cyc += 14;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x18F0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF803C0000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_sub(0x18EC)) as i16 as i64 as u64;
                n.div(n.r[14] as i32, n.r[15] as i32);
                n.r[24] = n.lo;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF803C0000u64;
                n.multu(n.r[24] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x18F4)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                cur_pc = 0x8026FEF8;
            }
            0x8026FEF8 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x1470)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[16] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x2A), 0u64 as u8);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8026FF1C;
                } else {
                    cur_pc = 0x8026FF18;
                }
            }
            0x8026FF18 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026FF18); return;
            }
            0x8026FF1C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FF34; return;
                } else {
                    cur_pc = 0x8026FF28;
                }
            }
            0x8026FF28 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8026FF34; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026FF30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ff30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FF30 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026FF30); return;
            }
            0x8026FF34 => {
                cyc += 8;
                n.r[8] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.div(n.r[9] as i32, n.r[10] as i32);
                n.r[11] = n.lo;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x8026FF58;
                } else {
                    cur_pc = 0x8026FF54;
                }
            }
            0x8026FF54 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026FF54); return;
            }
            0x8026FF58 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[10] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8026FF70;
                } else {
                    cur_pc = 0x8026FF64;
                }
            }
            0x8026FF64 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x8026FF70;
                } else {
                    cur_pc = 0x8026FF6C;
                }
            }
            0x8026FF6C => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8026FF6C); return;
            }
            0x8026FF70 => {
                cyc += 3;
                n.w8((n.r[29] as u32).wrapping_add(0x2B), n.r[12] as u8);
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270194; return;
                } else {
                    cur_pc = 0x8026FF7C;
                }
            }
            0x8026FF7C => {
                cyc += 11;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x4128)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x7)) as u64;
                n.r[10] = n.r8((n.r[29] as u32).wrapping_add(0x2B)) as u64;
                let b_taken = n.r[9] != n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270174; return;
                } else {
                    cur_pc = 0x8026FFA8;
                }
            }
            0x8026FFA8 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0x6)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270174; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8026FFB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8026ffb4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8026FFB4 => {
                cyc += 18;
                n.r[15] = n.r16((n.r[25] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[7] = n.r16(n.r[25] as u32) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[14] = n.r16((n.r[25] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[13] = ((n.r[6] as i32) >> 5) as i64 as u64;
                n.r[12] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[11] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.r[4] = n.r[11];
                n.r[5] = n.r[12];
                n.r[6] = n.r[13];
                n.r[31] = 0xFFFFFFFF8026FFFCu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8026A6F0; return;
            }
            0x8026FFFC => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4456)) as u64;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[2] as u32);
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x5E00)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80270174; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80270028; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

