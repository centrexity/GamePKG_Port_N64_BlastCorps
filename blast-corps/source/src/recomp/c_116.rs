// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802CEFD4 {
            if v_pc < 0x802CE7BC {
                if v_pc < 0x802CE424 {
                    if v_pc < 0x802CE1C4 {
                        if v_pc >= 0x802CE008 && v_pc <= 0x802CE094 { f_802ce008(n); }
                        else                         if v_pc >= 0x802CE0A8 && v_pc <= 0x802CE140 { f_802ce0a8(n); }
                        else                         if v_pc >= 0x802CE14C && v_pc <= 0x802CE1BC { f_802ce14c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CE1C4 && v_pc <= 0x802CE24C { f_802ce1c4(n); }
                        else                         if v_pc >= 0x802CE278 && v_pc <= 0x802CE2F8 { f_802ce278(n); }
                        else                         if v_pc >= 0x802CE304 && v_pc <= 0x802CE378 { f_802ce304(n); }
                        else                         if v_pc >= 0x802CE384 && v_pc <= 0x802CE418 { f_802ce384(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CE58C {
                        if v_pc >= 0x802CE424 && v_pc <= 0x802CE47C { f_802ce424(n); }
                        else                         if v_pc >= 0x802CE484 && v_pc <= 0x802CE4BC { f_802ce484(n); }
                        else                         if v_pc >= 0x802CE4F0 && v_pc <= 0x802CE570 { f_802ce4f0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CE58C && v_pc <= 0x802CE620 { f_802ce58c(n); }
                        else                         if v_pc >= 0x802CE62C && v_pc <= 0x802CE65C { f_802ce62c(n); }
                        else                         if v_pc >= 0x802CE6B8 && v_pc <= 0x802CE760 { f_802ce6b8(n); }
                        else                         if v_pc >= 0x802CE76C && v_pc <= 0x802CE7B8 { f_802ce76c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802CEB58 {
                    if v_pc < 0x802CE920 {
                        if v_pc >= 0x802CE7BC && v_pc <= 0x802CE7F8 { f_802ce7bc(n); }
                        else                         if v_pc >= 0x802CE808 && v_pc <= 0x802CE894 { f_802ce808(n); }
                        else                         if v_pc >= 0x802CE89C && v_pc <= 0x802CE90C { f_802ce89c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CE920 && v_pc <= 0x802CE990 { f_802ce920(n); }
                        else                         if v_pc >= 0x802CE994 && v_pc <= 0x802CEA28 { f_802ce994(n); }
                        else                         if v_pc >= 0x802CEA30 && v_pc <= 0x802CEACC { f_802cea30(n); }
                        else                         if v_pc >= 0x802CEAD4 && v_pc <= 0x802CEB48 { f_802cead4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CED60 {
                        if v_pc >= 0x802CEB58 && v_pc <= 0x802CEBF0 { f_802ceb58(n); }
                        else                         if v_pc >= 0x802CEC04 && v_pc <= 0x802CECA4 { f_802cec04(n); }
                        else                         if v_pc >= 0x802CECB8 && v_pc <= 0x802CED4C { f_802cecb8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CED60 && v_pc <= 0x802CEE00 { f_802ced60(n); }
                        else                         if v_pc >= 0x802CEE14 && v_pc <= 0x802CEE14 { f_802cee14(n); }
                        else                         if v_pc >= 0x802CEE94 && v_pc <= 0x802CEEFC { f_802cee94(n); }
                        else                         if v_pc >= 0x802CEF38 && v_pc <= 0x802CEFCC { f_802cef38(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802CF7AC {
                if v_pc < 0x802CF3E0 {
                    if v_pc < 0x802CF1A4 {
                        if v_pc >= 0x802CEFD4 && v_pc <= 0x802CF054 { f_802cefd4(n); }
                        else                         if v_pc >= 0x802CF078 && v_pc <= 0x802CF100 { f_802cf078(n); }
                        else                         if v_pc >= 0x802CF118 && v_pc <= 0x802CF16C { f_802cf118(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CF1A4 && v_pc <= 0x802CF1EC { f_802cf1a4(n); }
                        else                         if v_pc >= 0x802CF1F8 && v_pc <= 0x802CF294 { f_802cf1f8(n); }
                        else                         if v_pc >= 0x802CF2AC && v_pc <= 0x802CF334 { f_802cf2ac(n); }
                        else                         if v_pc >= 0x802CF33C && v_pc <= 0x802CF3CC { f_802cf33c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CF5B0 {
                        if v_pc >= 0x802CF3E0 && v_pc <= 0x802CF468 { f_802cf3e0(n); }
                        else                         if v_pc >= 0x802CF470 && v_pc <= 0x802CF50C { f_802cf470(n); }
                        else                         if v_pc >= 0x802CF514 && v_pc <= 0x802CF5A8 { f_802cf514(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CF5B0 && v_pc <= 0x802CF628 { f_802cf5b0(n); }
                        else                         if v_pc >= 0x802CF638 && v_pc <= 0x802CF684 { f_802cf638(n); }
                        else                         if v_pc >= 0x802CF6A0 && v_pc <= 0x802CF720 { f_802cf6a0(n); }
                        else                         if v_pc >= 0x802CF72C && v_pc <= 0x802CF72C { f_802cf72c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802CFBC0 {
                    if v_pc < 0x802CF94C {
                        if v_pc >= 0x802CF7AC && v_pc <= 0x802CF840 { f_802cf7ac(n); }
                        else                         if v_pc >= 0x802CF854 && v_pc <= 0x802CF8B8 { f_802cf854(n); }
                        else                         if v_pc >= 0x802CF8CC && v_pc <= 0x802CF8CC { f_802cf8cc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CF94C && v_pc <= 0x802CF9B0 { f_802cf94c(n); }
                        else                         if v_pc >= 0x802CF9E8 && v_pc <= 0x802CFA7C { f_802cf9e8(n); }
                        else                         if v_pc >= 0x802CFA8C && v_pc <= 0x802CFB00 { f_802cfa8c(n); }
                        else                         if v_pc >= 0x802CFB30 && v_pc <= 0x802CFB94 { f_802cfb30(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802CFE3C {
                        if v_pc >= 0x802CFBC0 && v_pc <= 0x802CFC44 { f_802cfbc0(n); }
                        else                         if v_pc >= 0x802CFC54 && v_pc <= 0x802CFCE0 { f_802cfc54(n); }
                        else                         if v_pc >= 0x802CFCE8 && v_pc <= 0x802CFD38 { f_802cfce8(n); }
                        else                         if v_pc >= 0x802CFD98 && v_pc <= 0x802CFE18 { f_802cfd98(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802CFE3C && v_pc <= 0x802CFEC8 { f_802cfe3c(n); }
                        else                         if v_pc >= 0x802CFED8 && v_pc <= 0x802CFF48 { f_802cfed8(n); }
                        else                         if v_pc >= 0x802CFF60 && v_pc <= 0x802CFFF0 { f_802cff60(n); }
                        else                         if v_pc >= 0x802CFFF8 && v_pc <= 0x802CFFF8 { f_802cfff8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802CE008 || nxt > 0x802CFFF8 { return; }
    }
}

pub fn f_802ce008(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE008 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[11] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802CE024;
                } else {
                    cur_pc = 0x802CE014;
                }
            }
            0x802CE014 => {
                cyc += 4;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x49E8)) as i32 as i64 as u64;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802CDFFC; return;
                } else {
                    cur_pc = 0x802CE024;
                }
            }
            0x802CE024 => {
                cyc += 6;
                n.r[6] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CE03Cu64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            0x802CE03C => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDFFC; return;
                } else {
                    cur_pc = 0x802CE044;
                }
            }
            0x802CE044 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CE04Cu64;
                n.cycles = cyc; n.pc = 0x802CE0E4; return;
            }
            0x802CE04C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CDFFC; return;
                } else {
                    cur_pc = 0x802CE054;
                }
            }
            0x802CE054 => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7410)) as i32 as i64 as u64;
                n.r[2] = n.r16(n.r[2] as u32) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802CE080;
                } else {
                    cur_pc = 0x802CE068;
                }
            }
            0x802CE068 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7412)) as i32 as i64 as u64;
                n.r[2] = n.r16(n.r[2] as u32) as u64;
                n.r[1] = 0xFFFu64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x802CE094;
                } else {
                    cur_pc = 0x802CE080;
                }
            }
            0x802CE080 => {
                cyc += 6;
                n.r[6] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7425), n.r[6] as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), n.r[6] as u8);
                cur_pc = 0x802CE094;
            }
            0x802CE094 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF803A0000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x742F)) as u64;
                n.r[2] = n.r[30];
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE0B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CE0A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce0a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE0A8 => {
                cyc += 4;
                n.w16((n.r[1] as u32).wrapping_add(0x7410), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7412), 0u64 as u16);
                cur_pc = 0x802CE0B4;
            }
            0x802CE0B4 => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE0E4 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[15]);
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[17]);
                n.r[20] = 0x0u64;
                n.r[13] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x6B30)) as i32 as i64 as u64;
                cur_pc = 0x802CE128;
            }
            0x802CE128 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                let b_taken = n.r[16] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE1CC; return;
                } else {
                    cur_pc = 0x802CE134;
                }
            }
            0x802CE134 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[16] != n.r[12];
                if b_taken {
                    n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CE128; return; }
                    cur_pc = 0x802CE128;
                } else {
                    cur_pc = 0x802CE140;
                }
            }
            0x802CE140 => {
                cyc += 3;
                n.r[17] = n.r8((n.r[15] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                let b_taken = n.r[17] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE1CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CE14C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce14c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE14C => {
                cyc += 3;
                n.r[17] = n.r8((n.r[15] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[17] != n.r[12];
                n.r[1] = 0x6u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE1CC; return;
                } else {
                    cur_pc = 0x802CE158;
                }
            }
            0x802CE158 => {
                cyc += 6;
                n.r[6] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[1];
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CE17C;
                } else {
                    cur_pc = 0x802CE170;
                }
            }
            0x802CE170 => {
                cyc += 3;
                n.r[1] = 0x3BDu64;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE140; return;
                } else {
                    cur_pc = 0x802CE17C;
                }
            }
            0x802CE17C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CE184u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            0x802CE184 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE140; return;
                } else {
                    cur_pc = 0x802CE18C;
                }
            }
            0x802CE18C => {
                cyc += 4;
                n.r[20] = 0xFFFFFFFF80360000u64;
                n.r[20] = n.r8((n.r[20] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[20] != n.r[12];
                if b_taken {
                    cur_pc = 0x802CE1A8;
                } else {
                    cur_pc = 0x802CE19C;
                }
            }
            0x802CE19C => {
                cyc += 4;
                n.r[20] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CD2), n.r[20] as u8);
                cur_pc = 0x802CE1A8;
            }
            0x802CE1A8 => {
                cyc += 3;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[12] != n.r[1];
                n.r[20] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802CE1BC;
                } else {
                    cur_pc = 0x802CE1B4;
                }
            }
            0x802CE1B4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CD3), n.r[20] as u8);
                cur_pc = 0x802CE1BC;
            }
            0x802CE1BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CE1C4u64;
                n.cycles = cyc; n.pc = 0x802CE204; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce1c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE1C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE140; return;
                } else {
                    cur_pc = 0x802CE1CC;
                }
            }
            0x802CE1CC => {
                cyc += 14;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE204 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                n.r[15] = ((n.r[6] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.r[16] = ((n.r[8] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                n.r[30] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802CE24C;
                } else {
                    cur_pc = 0x802CE244;
                }
            }
            0x802CE244 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE378; return;
                } else {
                    cur_pc = 0x802CE24C;
                }
            }
            0x802CE24C => {
                cyc += 11;
                n.fpu_mtc1(0, n.r[15] as u32);
                n.fpu_mtc1(2, n.r[16] as u32);
                n.r[1] = if (n.r[6] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                n.fpu_w(32, 0, 0);
                n.fpu_w(32, 2, 2);
                n.fpu_s(2, 0, 0, 0);
                n.fpu_s(2, 2, 2, 2);
                n.fpu_s(0, 0, 0, 2);
                let b_taken = n.r[1] != 0u64;
                n.fpu_s(4, 0, 0, 0);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE2F8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CE278; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce278(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE278 => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802CE2BC;
                } else {
                    cur_pc = 0x802CE284;
                }
            }
            0x802CE284 => {
                cyc += 12;
                n.r[6] = ((n.r[6] as u32).wrapping_sub(n.r[2] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[6] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802CE2B4u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802CE2B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE378; return;
                } else {
                    cur_pc = 0x802CE2BC;
                }
            }
            0x802CE2BC => {
                cyc += 12;
                n.r[4] = ((n.r[4] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[4] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802CE2ECu64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802CE2EC => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE378; return;
                } else {
                    cur_pc = 0x802CE2F8;
                }
            }
            0x802CE2F8 => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE340; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CE304; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce304(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE304 => {
                cyc += 12;
                n.r[2] = ((n.r[2] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[2] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802CE334u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802CE334 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x800)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CE378;
                } else {
                    cur_pc = 0x802CE340;
                }
            }
            0x802CE340 => {
                cyc += 12;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(2, n.r[8] as u32);
                n.r[1] = 0x47800000u64;
                n.fpu_w(32, 2, 2);
                n.fpu_s(3, 2, 2, 0);
                n.fpu_mtc1(0, n.r[1] as u32);
                n.fpu_s(2, 0, 0, 2);
                n.fpu_s(36, 0, 0, 0);
                n.r[3] = n.fpu_mfc1(0);
                n.r[31] = 0xFFFFFFFF802CE370u64;
                n.cycles = cyc; n.pc = 0x802AD7FC; return;
            }
            0x802CE370 => {
                cyc += 3;
                n.r[30] = ((n.r[30] as u32) >> 4) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0xC00)) as i32 as i64 as u64;
                cur_pc = 0x802CE378;
            }
            0x802CE378 => {
                cyc += 3;
                n.r[4] = ((n.r[30] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CE384u64;
                n.r[5] = ((n.r[30] as u32).wrapping_add(0xFFFFFC00)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029B7CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce384(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE384 => {
                cyc += 13;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE3B8 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = n.r16((n.r[2] as u32).wrapping_add(0x7410)) as u64;
                n.r[3] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = ((n.r[2] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[3] = n.r16((n.r[3] as u32).wrapping_add(0x7412)) as u64;
                let b_taken = (n.r[8] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CE404;
                } else {
                    cur_pc = 0x802CE400;
                }
            }
            0x802CE400 => {
                cyc += 2;
                n.r[8] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CE404;
            }
            0x802CE404 => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802CE418;
                } else {
                    cur_pc = 0x802CE410;
                }
            }
            0x802CE410 => {
                cyc += 3;
                n.r[7] = 0xFFFu64;
                n.r[8] = ((n.r[7] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CE418;
            }
            0x802CE418 => {
                cyc += 3;
                n.r[6] = ((n.r[3] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[6] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE428; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CE424; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce424(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE424 => {
                cyc += 2;
                n.r[6] = (0u32.wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CE428;
            }
            0x802CE428 => {
                cyc += 3;
                n.r[1] = if (n.r[6] as i64) < (2049i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802CE43C;
                } else {
                    cur_pc = 0x802CE434;
                }
            }
            0x802CE434 => {
                cyc += 3;
                n.r[7] = 0xFFFu64;
                n.r[6] = ((n.r[7] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CE43C;
            }
            0x802CE43C => {
                cyc += 3;
                n.r[1] = if (n.r[6] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802CE45C;
                } else {
                    cur_pc = 0x802CE448;
                }
            }
            0x802CE448 => {
                cyc += 3;
                n.r[4] = ((n.r[3] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                let b_taken = (n.r[4] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CE470;
                } else {
                    cur_pc = 0x802CE454;
                }
            }
            0x802CE454 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CE470;
                } else {
                    cur_pc = 0x802CE45C;
                }
            }
            0x802CE45C => {
                cyc += 4;
                n.r[4] = ((n.r[2] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (4096i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802CE470;
                } else {
                    cur_pc = 0x802CE46C;
                }
            }
            0x802CE46C => {
                cyc += 2;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFF001)) as i32 as i64 as u64;
                cur_pc = 0x802CE470;
            }
            0x802CE470 => {
                cyc += 3;
                n.r[1] = if (n.r[3] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[4] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE494; return;
                } else {
                    cur_pc = 0x802CE47C;
                }
            }
            0x802CE47C => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE4BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CE484; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce484(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE484 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802CE4BC;
                } else {
                    cur_pc = 0x802CE48C;
                }
            }
            0x802CE48C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CE4B0;
                } else {
                    cur_pc = 0x802CE494;
                }
            }
            0x802CE494 => {
                cyc += 3;
                n.r[1] = if (n.r[4] as i64) < (n.r[2] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[3] as i64) < (n.r[4] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802CE4B0;
                } else {
                    cur_pc = 0x802CE4A0;
                }
            }
            0x802CE4A0 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802CE4B0;
                } else {
                    cur_pc = 0x802CE4A8;
                }
            }
            0x802CE4A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CE4BC;
                } else {
                    cur_pc = 0x802CE4B0;
                }
            }
            0x802CE4B0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CE4B8u64;
                n.cycles = cyc; n.pc = 0x802A6F6C; return;
            }
            0x802CE4B8 => {
                cyc += 2;
                n.r[4] = n.r[2];
                cur_pc = 0x802CE4BC;
            }
            0x802CE4BC => {
                cyc += 13;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[2] = n.r[4];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce4f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE4F0 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7410)) as i32 as i64 as u64;
                n.w16(n.r[15] as u32, 0u64 as u16);
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7412)) as i32 as i64 as u64;
                n.r[16] = 0xFFFu64;
                n.w16(n.r[15] as u32, n.r[16] as u16);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x73F0), n.r[4] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x73F4), n.r[5] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x73F8), n.r[6] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x742F), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7427), 0u64 as u8);
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x6450)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x7408), n.r[15] as u32);
                cur_pc = 0x802CE570;
            }
            0x802CE570 => {
                cyc += 7;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7424)) as i32 as i64 as u64;
                n.w8(n.r[15] as u32, 0u64 as u8);
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7425)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CE58Cu64;
                n.w8(n.r[15] as u32, 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802BCBD8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce58c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE58C => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE5BC => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.w8((n.r[1] as u32).wrapping_add(0x742A), n.r[11] as u8);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.r[11] = ((n.r[4] as i32) >> 2) as i64 as u64;
                n.r[12] = ((n.r[5] as i32) >> 2) as i64 as u64;
                n.r[13] = ((n.r[6] as i32) >> 2) as i64 as u64;
                n.r[14] = ((n.r[7] as i32) >> 2) as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CE610u64;
                n.r[30] = 0x0u64;
                n.cycles = cyc; n.pc = 0x8029B02C; return;
            }
            0x802CE610 => {
                cyc += 4;
                n.r[16] = 0xFFFFFFFF803A0000u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0x742F)) as u64;
                let b_taken = n.r[16] == 0u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE62C; return;
                } else {
                    cur_pc = 0x802CE620;
                }
            }
            0x802CE620 => {
                cyc += 4;
                n.w16((n.r[1] as u32).wrapping_add(0x7410), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7412), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x802CE62C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce62c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE62C => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE65C => {
                cyc += 23;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFF9320)) as i32 as i64 as u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.w32(n.r[15] as u32, n.r[4] as u32);
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFF9324)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80400000u64;
                n.w32(n.r[17] as u32, n.r[5] as u32);
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF9328)) as i32 as i64 as u64;
                n.fpu_mtc1(12, 0u32);
                n.w16(n.r[14] as u32, n.r[6] as u16);
                n.r[31] = 0xFFFFFFFF802CE6B8u64;
                n.r[12] = n.r[7];
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce6b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE6B8 => {
                cyc += 16;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x6CE0), n.r[8] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.w32((n.r[1] as u32).wrapping_sub(0x6CDC), n.r[9] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE6F8 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[8] = n.r[4];
                n.r[9] = n.r[5];
                n.r[10] = ((n.r[6] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CE738u64;
                n.r[24] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A9DC0; return;
            }
            0x802CE738 => {
                cyc += 3;
                n.r[16] = n.r[11];
                n.r[31] = 0xFFFFFFFF802CE744u64;
                n.r[17] = n.r[30];
                n.cycles = cyc; n.pc = 0x802A9F24; return;
            }
            0x802CE744 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CE74Cu64;
                n.r[12] = n.r[11];
                n.cycles = cyc; n.pc = 0x802AA094; return;
            }
            0x802CE74C => {
                cyc += 2;
                let b_taken = n.r[5] != 0u64;
                n.r[1] = 0x5F50000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE79C; return;
                } else {
                    cur_pc = 0x802CE754;
                }
            }
            0x802CE754 => {
                cyc += 3;
                n.r[1] = n.r[1] | 0xE0FFu64;
                let b_taken = n.r[16] != n.r[1];
                n.r[1] = 0x5F50000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE774; return;
                } else {
                    cur_pc = 0x802CE760;
                }
            }
            0x802CE760 => {
                cyc += 3;
                n.r[1] = n.r[1] | 0xE0FFu64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE774; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CE76C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce76c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE76C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE7F4; return;
                } else {
                    cur_pc = 0x802CE774;
                }
            }
            0x802CE774 => {
                cyc += 4;
                n.r[15] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[18] = ((n.r[16] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CE788;
                } else {
                    cur_pc = 0x802CE784;
                }
            }
            0x802CE784 => {
                cyc += 2;
                n.r[15] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CE788;
            }
            0x802CE788 => {
                cyc += 2;
                let b_taken = (n.r[18] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CE794;
                } else {
                    cur_pc = 0x802CE790;
                }
            }
            0x802CE790 => {
                cyc += 2;
                n.r[18] = (0u32.wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CE794;
            }
            0x802CE794 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE7DC; return;
                } else {
                    cur_pc = 0x802CE79C;
                }
            }
            0x802CE79C => {
                cyc += 4;
                n.r[15] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CE7B0;
                } else {
                    cur_pc = 0x802CE7AC;
                }
            }
            0x802CE7AC => {
                cyc += 2;
                n.r[15] = (0u32.wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CE7B0;
            }
            0x802CE7B0 => {
                cyc += 2;
                let b_taken = (n.r[13] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE7BC; return;
                } else {
                    cur_pc = 0x802CE7B8;
                }
            }
            0x802CE7B8 => {
                cyc += 2;
                n.r[13] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE7BC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce7bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE7BC => {
                cyc += 3;
                n.r[18] = ((n.r[16] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                let b_taken = (n.r[18] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802CE7CC;
                } else {
                    cur_pc = 0x802CE7C8;
                }
            }
            0x802CE7C8 => {
                cyc += 2;
                n.r[18] = (0u32.wrapping_sub(n.r[18] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802CE7CC;
            }
            0x802CE7CC => {
                cyc += 3;
                n.r[1] = if (n.r[15] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[18] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802CE7DC;
                } else {
                    cur_pc = 0x802CE7D8;
                }
            }
            0x802CE7D8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802CE7F4;
                } else {
                    cur_pc = 0x802CE7E0;
                }
            }
            0x802CE7DC => {
                cyc += 2;
                n.r[1] = if (n.r[15] as i64) < (n.r[18] as i64) { 1 } else { 0 };
                cur_pc = 0x802CE7E0;
            }
            0x802CE7E0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802CE7F0;
                } else {
                    cur_pc = 0x802CE7E8;
                }
            }
            0x802CE7E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = n.r[12];
                if b_taken {
                    cur_pc = 0x802CE7F8;
                } else {
                    cur_pc = 0x802CE7F0;
                }
            }
            0x802CE7F0 => {
                cyc += 2;
                n.r[11] = n.r[16];
                cur_pc = 0x802CE7F4;
            }
            0x802CE7F4 => {
                cyc += 2;
                n.r[14] = 0x0u64;
                cur_pc = 0x802CE7F8;
            }
            0x802CE7F8 => {
                cyc += 4;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[2] = n.r[11];
                let b_taken = (n.r[2] as i64) >= 0;
                n.w8((n.r[1] as u32).wrapping_sub(0x6CD4), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE80C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CE808; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce808(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE808 => {
                cyc += 2;
                n.r[2] = 0x0u64;
                cur_pc = 0x802CE80C;
            }
            0x802CE80C => {
                cyc += 12;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE840 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0x19u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB8B8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802CE858;
            }
            0x802CE858 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802CE870;
                } else {
                    cur_pc = 0x802CE860;
                }
            }
            0x802CE860 => {
                cyc += 4;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CE858; return; }
                    cur_pc = 0x802CE858;
                } else {
                    cur_pc = 0x802CE870;
                }
            }
            0x802CE870 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE880 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0x19u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB8B8)) as i32 as i64 as u64;
                cur_pc = 0x802CE894;
            }
            0x802CE894 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE8B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CE89C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce89c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE89C => {
                cyc += 4;
                n.r[11] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[4];
                if b_taken {
                    cur_pc = 0x802CE8E8;
                } else {
                    cur_pc = 0x802CE8AC;
                }
            }
            0x802CE8AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE894; return;
                } else {
                    cur_pc = 0x802CE8B4;
                }
            }
            0x802CE8B4 => {
                cyc += 5;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[8] = 0x19u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB8B8)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802CE8C4;
            }
            0x802CE8C4 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802CE8FC;
                } else {
                    cur_pc = 0x802CE8CC;
                }
            }
            0x802CE8CC => {
                cyc += 4;
                n.r[11] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[10];
                if b_taken {
                    cur_pc = 0x802CE8E4;
                } else {
                    cur_pc = 0x802CE8DC;
                }
            }
            0x802CE8DC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CE8C4; return; }
                    cur_pc = 0x802CE8C4;
                } else {
                    cur_pc = 0x802CE8E4;
                }
            }
            0x802CE8E4 => {
                cyc += 2;
                n.w32(n.r[9] as u32, n.r[4] as u32);
                cur_pc = 0x802CE8E8;
            }
            0x802CE8E8 => {
                cyc += 6;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[5] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.w32((n.r[9] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w32((n.r[9] as u32).wrapping_add(0x10), n.r[4] as u32);
                cur_pc = 0x802CE8FC;
            }
            0x802CE8FC => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE90C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0x19u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB8B8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CE920; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce920(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE920 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802CE948;
                } else {
                    cur_pc = 0x802CE928;
                }
            }
            0x802CE928 => {
                cyc += 4;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[10] == n.r[4];
                if b_taken {
                    cur_pc = 0x802CE940;
                } else {
                    cur_pc = 0x802CE938;
                }
            }
            0x802CE938 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CE920; return; }
                    cur_pc = 0x802CE920;
                } else {
                    cur_pc = 0x802CE940;
                }
            }
            0x802CE940 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32(n.r[9] as u32, n.r[10] as u32);
                cur_pc = 0x802CE948;
            }
            0x802CE948 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE958 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = 0x0u64;
                n.r[8] = 0x19u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFB8B8)) as i32 as i64 as u64;
                cur_pc = 0x802CE970;
            }
            0x802CE970 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CE994; return;
                } else {
                    cur_pc = 0x802CE978;
                }
            }
            0x802CE978 => {
                cyc += 4;
                n.r[10] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[10] == n.r[4];
                if b_taken {
                    cur_pc = 0x802CE990;
                } else {
                    cur_pc = 0x802CE988;
                }
            }
            0x802CE988 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CE970; return; }
                    cur_pc = 0x802CE970;
                } else {
                    cur_pc = 0x802CE990;
                }
            }
            0x802CE990 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802CE994; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ce994(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CE994 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE9A4 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF9330)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4750), n.r[2] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CE9C8 => {
                cyc += 19;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB0)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[30]);
                n.r[13] = n.r[4];
                n.r[3] = n.r[5];
                n.r[10] = n.r[6];
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4750)) as i32 as i64 as u64;
                n.r[28] = 0x0u64;
                n.r[8] = 0x1u64;
                cur_pc = 0x802CEA10;
            }
            0x802CEA10 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CEA30; return;
                } else {
                    cur_pc = 0x802CEA18;
                }
            }
            0x802CEA18 => {
                cyc += 4;
                n.r[15] = n.r8((n.r[13] as u32).wrapping_add(0x14)) as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CEA28u64;
                n.w8((n.r[12] as u32).wrapping_add(0x51), n.r[8] as u8);
                n.cycles = cyc; n.pc = 0x802A41B0; return;
            }
            0x802CEA28 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x16)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CEA10; return; }
                    cur_pc = 0x802CEA10;
                } else {
                    n.cycles = cyc; n.pc = 0x802CEA30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cea30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CEA30 => {
                cyc += 14;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.w32((n.r[1] as u32).wrapping_sub(0x4750), n.r[12] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CEA68 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                cur_pc = 0x802CEA70;
            }
            0x802CEA70 => {
                cyc += 2;
                let b_taken = n.r[4] == n.r[5];
                if b_taken {
                    cur_pc = 0x802CEA84;
                } else {
                    cur_pc = 0x802CEA78;
                }
            }
            0x802CEA78 => {
                cyc += 3;
                n.w8((n.r[4] as u32).wrapping_add(0x51), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CEA70; return; }
                    cur_pc = 0x802CEA70;
                } else {
                    cur_pc = 0x802CEA84;
                }
            }
            0x802CEA84 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CEAA0 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w8((n.r[1] as u32).wrapping_sub(0x3E10), 0u64 as u8);
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[8] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CEB48; return;
                } else {
                    cur_pc = 0x802CEACC;
                }
            }
            0x802CEACC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CEAD4u64;
                n.r[11] = 0x96u64;
                n.cycles = cyc; n.pc = 0x802A396C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cead4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CEAD4 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x4428), n.r[18] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFBBB0)) as i32 as i64 as u64;
                cur_pc = 0x802CEAE4;
            }
            0x802CEAE4 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[10];
                if b_taken {
                    cur_pc = 0x802CEB48;
                } else {
                    cur_pc = 0x802CEAEC;
                }
            }
            0x802CEAEC => {
                cyc += 10;
                n.r[12] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 5) as i32 as i64 as u64;
                n.w32(n.r[11] as u32, n.r[15] as u32);
                n.r[13] = n.r16((n.r[9] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 5) as i32 as i64 as u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[14] = n.r16((n.r[9] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 5) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CEB14u64;
                n.w32((n.r[11] as u32).wrapping_add(0x8), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x802CEE14; return;
            }
            0x802CEB14 => {
                cyc += 13;
                n.r[12] = 0x280u64;
                n.w32((n.r[11] as u32).wrapping_add(0xC), n.r[12] as u32);
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0x6)) as u64;
                n.w16((n.r[11] as u32).wrapping_add(0x10), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[11] as u32).wrapping_add(0x12), n.r[12] as u16);
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x3E10)) as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3E10), n.r[12] as u8);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CEAE4; return; }
                    cur_pc = 0x802CEAE4;
                } else {
                    cur_pc = 0x802CEB48;
                }
            }
            0x802CEB48 => {
                cyc += 4;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x3E10)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CEE00; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CEB58; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ceb58(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CEB58 => {
                cyc += 28;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3E20), n.r[11] as u32);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3E1C), n.r[11] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3E18), n.r[11] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x3E14), n.r[11] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x300)) as i32 as i64 as u64;
                n.w32(n.r[10] as u32, n.r[11] as u32);
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x4428)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[22] as u32).wrapping_sub(0x3E20)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[23] as u32).wrapping_sub(0x3E1C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802CEBC8u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802CEBC8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CEBDCu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802CEBDC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CEBF0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CEBF0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CEC04u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cec04(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CEC04 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CEC1Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802CEC1C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CEC30u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CEC30 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802CEC44u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CEC44 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CEC54u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802CEC54 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CEC68u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CEC68 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802CEC7Cu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CEC7C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CEC90u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802CEC90 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CECA4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CECA4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CECB8u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cecb8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CECB8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CECCCu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CECCC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802CECE0u64;
                n.r[3] = 0x2u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802CECE0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802CECF4u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CECF4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802CED08u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802CED08 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[31] = 0xFFFFFFFF802CED1Cu64;
                n.r[3] = 0xFFFFFFFFFFFFFFFFu64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CED1C => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x4428)) as i32 as i64 as u64;
                n.r[22] = n.r32((n.r[22] as u32).wrapping_sub(0x3E18)) as i32 as i64 as u64;
                n.r[23] = n.r32((n.r[23] as u32).wrapping_sub(0x3E14)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802CED4Cu64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802CED4C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CED60u64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802ced60(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CED60 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CED74u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CED74 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CED88u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            0x802CED88 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CEDA0u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802CEDA0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CEDB4u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CEDB4 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802CEDC8u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CEDC8 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CEDD8u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802CEDD8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CEDECu64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CEDEC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802CEE00u64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CEE00 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cee14(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CEE14 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_sub(0x3E10)) as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[4] = 0x80u64;
                n.multu(n.r[3] as u32, n.r[4] as u32);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[19]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFBAB0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[3] = n.lo;
                n.r[2] = ((n.r[2] as u32).wrapping_add(n.r[3] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[16] = ((n.r[14] as u32).wrapping_add(0xFFFFFFF6)) as i32 as i64 as u64;
                n.r[17] = ((n.r[12] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[18] = ((n.r[13] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[19] = ((n.r[14] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.w16(n.r[2] as u32, n.r[15] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x2), n.r[13] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x4), n.r[16] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x10), n.r[15] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x12), n.r[18] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x14), n.r[16] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x20), n.r[17] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x22), n.r[13] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x24), n.r[16] as u16);
                n.cycles = cyc; n.pc = 0x802CEE94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cee94(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CEE94 => {
                cyc += 26;
                n.w16((n.r[2] as u32).wrapping_add(0x30), n.r[17] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x32), n.r[18] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x34), n.r[16] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x40), n.r[15] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x42), n.r[13] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x44), n.r[19] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x50), n.r[15] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x52), n.r[18] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x54), n.r[19] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x60), n.r[17] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x62), n.r[13] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x64), n.r[19] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x70), n.r[17] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x72), n.r[18] as u16);
                n.w16((n.r[2] as u32).wrapping_add(0x74), n.r[19] as u16);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CEEFC => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA8)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x3E10)) as u64;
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
                let b_taken = n.r[11] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[30]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CF16C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CEF38; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cef38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CEF38 => {
                cyc += 20;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x4428)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFEF0000u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.r[9] = n.r32((n.r[8] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80000000u64;
                n.r[1] = ((n.r[1] as u32) << 10) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.w32(n.r[4] as u32, n.r[1] as u32);
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[20] = 0xFFFFFFFF80400000u64;
                n.r[21] = 0xFFFFFFFF80400000u64;
                n.r[11] = n.r[7];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[20] = n.r8((n.r[20] as u32).wrapping_sub(0x3E10)) as u64;
                n.r[22] = 0x0u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0xFFFFBBB0)) as i32 as i64 as u64;
                cur_pc = 0x802CEF84;
            }
            0x802CEF84 => {
                cyc += 2;
                let b_taken = n.r[20] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CF118; return;
                } else {
                    cur_pc = 0x802CEF8C;
                }
            }
            0x802CEF8C => {
                cyc += 3;
                n.r[10] = n.r16((n.r[21] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x802CEFB8;
                } else {
                    cur_pc = 0x802CEF98;
                }
            }
            0x802CEF98 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802CEFAC;
                } else {
                    cur_pc = 0x802CEFA0;
                }
            }
            0x802CEFA0 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF80400000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x3E1C)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CEFD4; return;
                } else {
                    cur_pc = 0x802CEFAC;
                }
            }
            0x802CEFAC => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF80400000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x3E20)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CEFD4; return;
                } else {
                    cur_pc = 0x802CEFB8;
                }
            }
            0x802CEFB8 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    cur_pc = 0x802CEFCC;
                } else {
                    cur_pc = 0x802CEFC0;
                }
            }
            0x802CEFC0 => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF80400000u64;
                let b_taken = 0u64 == 0u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x3E14)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CEFD4; return;
                } else {
                    cur_pc = 0x802CEFCC;
                }
            }
            0x802CEFCC => {
                cyc += 3;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x3E18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CEFD4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cefd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CEFD4 => {
                cyc += 31;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[10] = ((n.r[6] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[4] as u32).wrapping_add(0xC), n.r[10] as u32);
                n.r[10] = 0x80u64;
                n.multu(n.r[10] as u32, n.r[22] as u32);
                n.r[1] = 0xFFFFFFFFFFEF0000u64;
                n.r[1] = n.r[1] | 0x7u64;
                n.r[1] = ((n.r[1] as u32) << 10) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x6u64;
                n.w32(n.r[4] as u32, n.r[1] as u32);
                n.r[1] = 0x6000000u64;
                n.w32((n.r[4] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[8] = 0x700000u64;
                n.r[8] = n.r[8] | 0x80u64;
                n.r[1] = 0x4000000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[1] = n.r[1] | n.r[8];
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFBAB0)) as i32 as i64 as u64;
                n.r[10] = n.lo;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[1] as u32);
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[8] = 0x0u64;
                n.r[1] = 0xFFFFFFFFBE000000u64;
                n.r[9] = 0x140u64;
                n.r[1] = n.r[1] | n.r[8];
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.w32((n.r[6] as u32).wrapping_add(0xC), n.r[9] as u32);
                cur_pc = 0x802CF04C;
            }
            0x802CF04C => {
                cyc += 3;
                n.r[8] = n.r32(n.r[21] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[21] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                cur_pc = 0x802CF054;
            }
            0x802CF054 => {
                cyc += 9;
                n.r[10] = n.r32((n.r[21] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 11) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 11) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CF078u64;
                n.r[10] = ((n.r[10] as u32) << 11) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACA60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf078(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF078 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CF080u64;
                n.r[18] = n.r[11];
                n.cycles = cyc; n.pc = 0x802AC8CC; return;
            }
            0x802CF080 => {
                cyc += 33;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.r[13] = ((n.r[11] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = 0x1040000u64;
                n.r[1] = n.r[1] | 0x40u64;
                n.w32(n.r[6] as u32, n.r[1] as u32);
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x4428)) as i32 as i64 as u64;
                n.r[1] = 0x6000000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[12] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[1] as u32);
                n.w32((n.r[6] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80000000u64;
                n.r[1] = 0xFFFFFFFFBD000000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x10), n.r[1] as u32);
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0x0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[6] as u32).wrapping_sub(0x4), n.r[10] as u32);
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[1] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFB8000000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32(n.r[6] as u32, n.r[1] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802CF100;
            }
            0x802CF100 => {
                cyc += 6;
                n.w32((n.r[6] as u32).wrapping_sub(0x4), 0u32);
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CEF84; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CF118; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf118(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF118 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[5] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                if b_taken {
                    cur_pc = 0x802CF13C;
                } else {
                    cur_pc = 0x802CF128;
                }
            }
            0x802CF128 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3E1C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x3E20)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CF14C;
                } else {
                    cur_pc = 0x802CF13C;
                }
            }
            0x802CF13C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3E20)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x3E1C)) as i32 as i64 as u64;
                cur_pc = 0x802CF14C;
            }
            0x802CF14C => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802CF160u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CF160 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                cur_pc = 0x802CF16C;
            }
            0x802CF16C => {
                cyc += 14;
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
                n.r[2] = n.r[4];
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf1a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF1A4 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x43E0)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x43E4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x43E8)) as i32 as i64 as u64;
                cur_pc = 0x802CF1BC;
            }
            0x802CF1BC => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802CF1CC;
            }
            0x802CF1CC => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3E10)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFBBB0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.r[11] = ((n.r[11] as i32) >> 5) as i64 as u64;
                n.r[12] = ((n.r[12] as i32) >> 5) as i64 as u64;
                cur_pc = 0x802CF1E4;
            }
            0x802CF1E4 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CF3CC; return;
                } else {
                    cur_pc = 0x802CF1EC;
                }
            }
            0x802CF1EC => {
                cyc += 3;
                n.r[13] = n.r16((n.r[9] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CF3C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CF1F8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf1f8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF1F8 => {
                cyc += 30;
                n.r[13] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as i32) >> 5) as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.multu(n.r[13] as u32, n.r[13] as u32);
                n.r[14] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as i32) >> 5) as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = n.lo;
                n.multu(n.r[14] as u32, n.r[14] as u32);
                n.r[14] = n.lo;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[15] as u32);
                n.r[15] = n.lo;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(0, n.r[13] as u32);
                n.fpu_w(32, 0, 0);
                n.fpu_s(4, 0, 0, 0);
                n.fpu_s(36, 0, 0, 0);
                n.r[13] = n.fpu_mfc1(0);
                n.r[1] = if (n.r[13] as i64) < (76i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CF3C0; return;
                } else {
                    cur_pc = 0x802CF270;
                }
            }
            0x802CF270 => {
                cyc += 9;
                n.fpu_mtc1(0, 0u32);
                n.r[13] = 0x1u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[9] as u32).wrapping_add(0x10), n.r[13] as u16);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x2u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CF294u64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            0x802CF294 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFBBE0)) as i32 as i64 as u64;
                n.r[2] = 0x1u64;
                n.r[3] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CF2ACu64;
                n.fpu_s(6, 0, 0, 0);
                n.cycles = cyc; n.pc = 0x802A0360; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf2ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF2AC => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF08)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[4]);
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
                n.w64((n.r[29] as u32).wrapping_add(0xE8), n.r[29]);
                n.w64((n.r[29] as u32).wrapping_add(0xF0), n.r[30]);
                cur_pc = 0x802CF32C;
            }
            0x802CF32C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CF334u64;
                n.r[4] = n.r[8];
                n.cycles = cyc; n.pc = 0x80285B68; return;
            }
            0x802CF334 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CF33Cu64;
                n.cycles = cyc; n.pc = 0x80285CA0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf33c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF33C => {
                cyc += 33;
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
                n.r[31] = 0xFFFFFFFF802CF3C0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CF3E0; return;
            }
            0x802CF3C0 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CF1E4; return;
                } else {
                    cur_pc = 0x802CF3CC;
                }
            }
            0x802CF3CC => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf3e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF3E0 => {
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
                cur_pc = 0x802CF460;
            }
            0x802CF460 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CF468u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A5E60; return;
            }
            0x802CF464 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                cur_pc = 0x802CF468;
            }
            0x802CF468 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CF470u64;
                n.cycles = cyc; n.pc = 0x802C049C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf470(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF470 => {
                cyc += 10;
                n.r[16] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[18] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = 0x18u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0xC350u64;
                n.r[16] = ((n.r[16] as u32) << 11) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32) << 11) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32) << 11) as i32 as i64 as u64;
                cur_pc = 0x802CF494;
            }
            0x802CF494 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CF514; return;
                } else {
                    cur_pc = 0x802CF49C;
                }
            }
            0x802CF49C => {
                cyc += 28;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3FF8)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[17] as u32);
                n.r[19] = 0xA0000u64;
                n.r[4] = 0xFFFFFFFFFC180000u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0xC), n.r[7] as u32);
                n.r[19] = 0x36B0u64;
                n.w16((n.r[3] as u32).wrapping_add(0x2C), n.r[6] as u16);
                n.r[4] = 0x15u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[16] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x8), n.r[18] as u32);
                n.r[7] = ((n.r[7] as u32).wrapping_add(n.r[19] as u32)) as i32 as i64 as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x24), 0u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w8((n.r[3] as u32).wrapping_add(0x2E), 0u64 as u8);
                n.w8((n.r[3] as u32).wrapping_add(0x30), 0u64 as u8);
                n.w8((n.r[3] as u32).wrapping_add(0x31), n.r[4] as u8);
                n.w8((n.r[3] as u32).wrapping_add(0x34), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802CF50Cu64;
                n.w8((n.r[3] as u32).wrapping_add(0x35), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802C04F0; return;
            }
            0x802CF50C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CF494; return; }
                    cur_pc = 0x802CF494;
                } else {
                    n.cycles = cyc; n.pc = 0x802CF514; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf514(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF514 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x7738)) as i32 as i64 as u64;
                n.r[5] = 0x5Eu64;
                n.r[31] = 0xFFFFFFFF802CF528u64;
                n.r[6] = 0x0u64;
                n.cycles = cyc; n.pc = 0x80260650; return;
            }
            0x802CF528 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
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
                cur_pc = 0x802CF5A8;
            }
            0x802CF5A8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf5b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF5B0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802CF5C0;
            }
            0x802CF5C0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3E10)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFBBB0)) as i32 as i64 as u64;
                cur_pc = 0x802CF5CC;
            }
            0x802CF5CC => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802CF614;
                } else {
                    cur_pc = 0x802CF5D4;
                }
            }
            0x802CF5D4 => {
                cyc += 3;
                n.r[13] = n.r16((n.r[9] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    cur_pc = 0x802CF608;
                } else {
                    cur_pc = 0x802CF5E0;
                }
            }
            0x802CF5E0 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[31] = 0xFFFFFFFF802CF5F8u64;
                n.r[4] = n.r[8];
                n.cycles = cyc; n.pc = 0x80285AB0; return;
            }
            0x802CF5F8 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                cur_pc = 0x802CF608;
            }
            0x802CF608 => {
                cyc += 3;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CF5CC; return; }
                    cur_pc = 0x802CF5CC;
                } else {
                    cur_pc = 0x802CF614;
                }
            }
            0x802CF614 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CF628 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.cycles = cyc; n.pc = 0x802CF638; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf638(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF638 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3E10)) as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFBBB0)) as i32 as i64 as u64;
                cur_pc = 0x802CF644;
            }
            0x802CF644 => {
                cyc += 2;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x802CF684;
                } else {
                    cur_pc = 0x802CF64C;
                }
            }
            0x802CF64C => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.r[31] = 0xFFFFFFFF802CF664u64;
                n.r[4] = n.r[8];
                n.cycles = cyc; n.pc = 0x80285B10; return;
            }
            0x802CF664 => {
                cyc += 8;
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.w16((n.r[9] as u32).wrapping_add(0x10), n.r[2] as u16);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802CF644; return; }
                    cur_pc = 0x802CF644;
                } else {
                    cur_pc = 0x802CF684;
                }
            }
            0x802CF684 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf6a0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF6A0 => {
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
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC5B4)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.w32(n.r[9] as u32, n.r[18] as u32);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFF8070)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5B8)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5BC)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32(n.r[4] as u32, n.r[3] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC5B8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5BC)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = 0xFu64;
                n.r[31] = 0xFFFFFFFF802CF720u64;
                n.r[5] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A1388; return;
            }
            0x802CF720 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802CF72Cu64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC500)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A754C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf72c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF72C => {
                cyc += 33;
                n.r[9] = 0xAFu64;
                n.w16((n.r[28] as u32).wrapping_add(0x52), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x54), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFF51u64;
                n.w16((n.r[28] as u32).wrapping_add(0x56), n.r[9] as u16);
                n.r[9] = 0xFAu64;
                n.w16((n.r[28] as u32).wrapping_add(0x58), n.r[9] as u16);
                n.r[9] = 0xAFu64;
                n.w16((n.r[28] as u32).wrapping_add(0x5A), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFF06u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5C), n.r[9] as u16);
                n.r[9] = 0x140u64;
                n.w16((n.r[28] as u32).wrapping_add(0x5E), n.r[9] as u16);
                n.r[9] = 0x1F4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x60), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFEC0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x62), n.r[9] as u16);
                n.r[9] = 0x1F4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x64), n.r[9] as u16);
                n.r[9] = 0x140u64;
                n.w16((n.r[28] as u32).wrapping_add(0x66), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFFFFFFFE0Cu64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x68), n.r[9] as u16);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[15] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.w32(n.r[8] as u32, n.r[19] as u32);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CF7AC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf7ac(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF7AC => {
                cyc += 12;
                n.w32(n.r[8] as u32, n.r[16] as u32);
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w16(n.r[20] as u32, n.r[17] as u16);
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[17] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x74), n.r[17] as u16);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CF7DCu64;
                n.r[24] = 0xFu64;
                n.cycles = cyc; n.pc = 0x802A992C; return;
            }
            0x802CF7DC => {
                cyc += 15;
                n.r[10] = 0xFFFFFFFF80400000u64;
                n.r[22] = 0xFFFFFFFF80400000u64;
                n.r[23] = 0xFFFFFFFF80400000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFC5B4)) as i32 as i64 as u64;
                n.r[22] = ((n.r[22] as u32).wrapping_add(0xFFFFC5B8)) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32).wrapping_add(0xFFFFC5BC)) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.r[22] = n.r32(n.r[22] as u32) as i32 as i64 as u64;
                n.r[23] = n.r32(n.r[23] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[9] = n.r[10];
                n.r[3] = n.r[22];
                n.r[31] = 0xFFFFFFFF802CF818u64;
                n.r[4] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029F85C; return;
            }
            0x802CF818 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CF82Cu64;
                n.r[3] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802A039C; return;
            }
            0x802CF82C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CF840u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A03D4; return;
            }
            0x802CF840 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CF854u64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A040C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf854(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF854 => {
                cyc += 6;
                n.fpu_mtc1(0, 0u32);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CF86Cu64;
                n.r[3] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0480; return;
            }
            0x802CF86C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CF880u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CF880 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[2] = n.r[22];
                n.r[31] = 0xFFFFFFFF802CF894u64;
                n.r[3] = n.r[23];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CF894 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CF8A4u64;
                n.r[2] = 0x0u64;
                n.cycles = cyc; n.pc = 0x802A0320; return;
            }
            0x802CF8A4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[2] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802CF8B8u64;
                n.r[3] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A0290; return;
            }
            0x802CF8B8 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[2] = n.r[23];
                n.r[31] = 0xFFFFFFFF802CF8CCu64;
                n.r[3] = n.r[22];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf8cc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF8CC => {
                cyc += 33;
                n.r[9] = 0xFFFFFFFFFFFFFF4Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x78), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7A), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7C), n.r[9] as u16);
                n.r[9] = 0x0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x7E), n.r[9] as u16);
                n.r[9] = 0x118u64;
                n.w16((n.r[28] as u32).wrapping_add(0x80), n.r[9] as u16);
                n.r[9] = 0x4u64;
                n.w16((n.r[28] as u32).wrapping_add(0x82), n.r[9] as u16);
                n.r[9] = 0x118u64;
                n.w16((n.r[28] as u32).wrapping_add(0x84), n.r[9] as u16);
                n.r[9] = 0x12Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x86), n.r[9] as u16);
                n.r[9] = 0x5u64;
                n.w16((n.r[28] as u32).wrapping_add(0x88), n.r[9] as u16);
                n.r[9] = 0x12Cu64;
                n.w16((n.r[28] as u32).wrapping_add(0x8A), n.r[9] as u16);
                n.r[9] = 0x136u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8C), n.r[9] as u16);
                n.r[9] = 0x3u64;
                n.w16((n.r[28] as u32).wrapping_add(0x8E), n.r[9] as u16);
                n.r[9] = 0x136u64;
                n.w16((n.r[28] as u32).wrapping_add(0x90), n.r[9] as u16);
                n.r[9] = 0x140u64;
                n.w16((n.r[28] as u32).wrapping_add(0x92), n.r[9] as u16);
                n.r[9] = 0x2u64;
                n.w16((n.r[28] as u32).wrapping_add(0x94), n.r[9] as u16);
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC5C2)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CF94C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf94c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF94C => {
                cyc += 15;
                n.w8(n.r[9] as u32, 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A3D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A3C), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC5B4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFu64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CF988u64;
                n.r[11] = 0x32C8u64;
                n.cycles = cyc; n.pc = 0x8029C354; return;
            }
            0x802CF988 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.r[4] = 0xFu64;
                n.r[5] = 0x3Cu64;
                n.r[6] = 0x19u64;
                n.r[31] = 0xFFFFFFFF802CF9A0u64;
                n.r[7] = 0x19u64;
                n.cycles = cyc; n.pc = 0x80258230; return;
            }
            0x802CF9A0 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CF9B0u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), n.r[9] as u8);
                n.cycles = cyc; n.pc = 0x802CFDE8; return;
            }
            0x802CF9B0 => {
                cyc += 14;
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[28] as u32).wrapping_add(0x9A), 0u64 as u8);
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC5B4)) as i32 as i64 as u64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[10] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5BC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC5B8)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CF9E8u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AA838; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cf9e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CF9E8 => {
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
            0x802CFA0C => {
                cyc += 2;
                n.r[28] = 0xFFFFFFFF80400000u64;
                cur_pc = 0x802CFA10;
            }
            0x802CFA10 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC500)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w8((n.r[28] as u32).wrapping_add(0x99), 0u64 as u8);
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x444C)) as i32 as i64 as u64;
                n.r[9] = 0xBB8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4450)) as i32 as i64 as u64;
                n.r[9] = 0x3E8u64;
                n.w16(n.r[8] as u32, n.r[9] as u16);
                n.r[31] = 0xFFFFFFFF802CFA48u64;
                n.r[5] = 0xCEu64;
                n.cycles = cyc; n.pc = 0x802C4310; return;
            }
            0x802CFA48 => {
                cyc += 4;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CFA58 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC500)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[4] == n.r[1];
                n.r[2] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CFAA0; return;
                } else {
                    cur_pc = 0x802CFA7C;
                }
            }
            0x802CFA7C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CFAA0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CFA8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cfa8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CFA8C => {
                cyc += 4;
                n.r[4] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802CFAA0;
                } else {
                    cur_pc = 0x802CFA9C;
                }
            }
            0x802CFA9C => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x802CFAA0;
            }
            0x802CFAA0 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CFAB4 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[28]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC500)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w16((n.r[28] as u32).wrapping_add(0x76), 0u64 as u16);
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x3A48)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x3A44)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFAE4u64;
                n.r[6] = 0x100u64;
                n.cycles = cyc; n.pc = 0x802A7764; return;
            }
            0x802CFAE4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFAECu64;
                n.cycles = cyc; n.pc = 0x802C444C; return;
            }
            0x802CFAEC => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802CFB00 => {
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
                n.cycles = cyc; n.pc = 0x802CFB30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cfb30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CFB30 => {
                cyc += 21;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC500)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[16] = 0xFFFFFFFF80400000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[16] = n.r32(n.r[16] as u32) as i32 as i64 as u64;
                n.r[10] = n.r32(n.r[18] as u32) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                cur_pc = 0x802CFB80;
            }
            0x802CFB80 => {
                cyc += 3;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFB8Cu64;
                n.r[24] = 0xFu64;
                n.cycles = cyc; n.pc = 0x802A9A60; return;
            }
            0x802CFB8C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFB94u64;
                n.cycles = cyc; n.pc = 0x802D05D8; return;
            }
            0x802CFB94 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFBC0u64;
                n.r[5] = 0xFu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cfbc0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CFBC0 => {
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
            0x802CFC10 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[11] = 0xFFFFFFFF80400000u64;
                n.r[12] = 0xFFFFFFFF80400000u64;
                n.r[13] = 0xFFFFFFFF80400000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[7] = 0xFu64;
                n.r[11] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFC44u64;
                n.r[13] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ABD54; return;
            }
            0x802CFC44 => {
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

pub fn f_802cfc54(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CFC54 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[9]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[12]);
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC500)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[8] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFC90u64;
                n.r[9] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802CFC90 => {
                cyc += 8;
                n.r[10] = n.r16((n.r[28] as u32).wrapping_add(0x4C)) as u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6A), n.r[11] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x6C), n.r[12] as u16);
                n.r[2] = 0x0u64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFCB0u64;
                n.w16((n.r[28] as u32).wrapping_add(0x6E), n.r[10] as u16);
                n.cycles = cyc; n.pc = 0x802A94A4; return;
            }
            0x802CFCB0 => {
                cyc += 3;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFCBCu64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAD0C; return;
            }
            0x802CFCBC => {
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
            0x802CFCE0 => {
                cyc += 3;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC500)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CFCE8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cfce8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CFCE8 => {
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
                n.r[31] = 0xFFFFFFFF802CFD1Cu64;
                n.r[18] = n.r16((n.r[28] as u32).wrapping_add(0x72)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AB9A4; return;
            }
            0x802CFD1C => {
                cyc += 5;
                n.w16((n.r[28] as u32).wrapping_add(0x4E), n.r[8] as u16);
                n.w16((n.r[28] as u32).wrapping_add(0x4C), n.r[8] as u16);
                n.r[8] = n.r16((n.r[28] as u32).wrapping_add(0x6A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFD30u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x6C)) as i16 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802AAE54; return;
            }
            0x802CFD30 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFD38u64;
                n.cycles = cyc; n.pc = 0x802D0784; return;
            }
            0x802CFD38 => {
                cyc += 24;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[11];
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[9] = n.r[12];
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[25] = 0x1F4u64;
                n.r[30] = 0x15Eu64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFD98u64;
                n.r[24] = 0xFu64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cfd98(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CFD98 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFDA0u64;
                n.cycles = cyc; n.pc = 0x802D05D8; return;
            }
            0x802CFDA0 => {
                cyc += 11;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFDCCu64;
                n.r[5] = 0xFu64;
                n.cycles = cyc; n.pc = 0x802A133C; return;
            }
            0x802CFDCC => {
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
            0x802CFDE8 => {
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
                cur_pc = 0x802CFE18;
            }
            0x802CFE18 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.fpu_sdc1(20, n.r[29] as u32);
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x8));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(28, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(30, (n.r[29] as u32).wrapping_add(0x28));
                n.r[31] = 0xFFFFFFFF802CFE3Cu64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802CFC10; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cfe3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CFE3C => {
                cyc += 11;
                n.r[28] = 0xFFFFFFFF80400000u64;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFC500)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFE68u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A75DC; return;
            }
            0x802CFE68 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFE70u64;
                n.r[5] = 0x76u64;
                n.cycles = cyc; n.pc = 0x802C4724; return;
            }
            0x802CFE70 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[28] as u32).wrapping_add(0x9A)) as i8 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x802CFE84;
                } else {
                    cur_pc = 0x802CFE7C;
                }
            }
            0x802CFE7C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFE84u64;
                n.cycles = cyc; n.pc = 0x802D02F8; return;
            }
            0x802CFE84 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x7BFF)) as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802CFE9C;
                } else {
                    cur_pc = 0x802CFE94;
                }
            }
            0x802CFE94 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFE9Cu64;
                n.cycles = cyc; n.pc = 0x802CB690; return;
            }
            0x802CFE9C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFEA4u64;
                n.cycles = cyc; n.pc = 0x802D0784; return;
            }
            0x802CFEA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFEACu64;
                n.cycles = cyc; n.pc = 0x802D0710; return;
            }
            0x802CFEAC => {
                cyc += 7;
                n.r[14] = ((n.r[28] as u32).wrapping_add(0x76)) as i32 as i64 as u64;
                n.r[15] = 0x3u64;
                n.r[16] = ((n.r[28] as u32).wrapping_add(0x96)) as i32 as i64 as u64;
                n.r[17] = ((n.r[28] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[18] = 0x10u64;
                n.r[31] = 0xFFFFFFFF802CFEC8u64;
                n.r[20] = ((n.r[28] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7E70; return;
            }
            0x802CFEC8 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80400000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x3A3C)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802CFEE8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802CFED8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cfed8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CFED8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFEE0u64;
                n.cycles = cyc; n.pc = 0x802A785C; return;
            }
            0x802CFEE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CFEF4;
                } else {
                    cur_pc = 0x802CFEE8;
                }
            }
            0x802CFEE8 => {
                cyc += 4;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3A3C), n.r[9] as u8);
                cur_pc = 0x802CFEF4;
            }
            0x802CFEF4 => {
                cyc += 6;
                n.r[9] = ((n.r[28] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[13] = 0x1F40u64;
                n.r[21] = ((n.r[28] as u32).wrapping_add(0x4E)) as i32 as i64 as u64;
                n.r[22] = ((n.r[28] as u32).wrapping_add(0x99)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFF0Cu64;
                n.r[23] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802A7FD8; return;
            }
            0x802CFF0C => {
                cyc += 3;
                n.r[23] = ((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFF18u64;
                n.r[24] = ((n.r[28] as u32).wrapping_add(0x0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A83B8; return;
            }
            0x802CFF18 => {
                cyc += 5;
                n.r[1] = 0x43FA0000u64;
                n.fpu_mtc1(2, n.r[1] as u32);
                n.r[24] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802CFF2Cu64;
                n.r[15] = 0xFu64;
                n.cycles = cyc; n.pc = 0x802A843C; return;
            }
            0x802CFF2C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x3A3D)) as i8 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802CFF48;
                } else {
                    cur_pc = 0x802CFF3C;
                }
            }
            0x802CFF3C => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[31] = 0xFFFFFFFF802CFF48u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC5C0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802A7070; return;
            }
            0x802CFF48 => {
                cyc += 6;
                n.r[15] = 0xFFFFFFFF80400000u64;
                n.r[17] = 0xFFFFFFFF80400000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFF60u64;
                n.r[12] = n.r16(n.r[21] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802A860C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cff60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CFF60 => {
                cyc += 14;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[18] = 0xFFFFFFFF80400000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF5), n.r[24] as u8);
                n.r[18] = ((n.r[18] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[25] = 0x1F4u64;
                n.r[30] = 0x15Eu64;
                n.r[3] = ((n.r[28] as u32).wrapping_add(0x52)) as i32 as i64 as u64;
                n.r[5] = ((n.r[28] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[6] = ((n.r[28] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[7] = ((n.r[28] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[11] = ((n.r[28] as u32).wrapping_add(0x5E)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802CFF98u64;
                n.r[24] = 0xFu64;
                n.cycles = cyc; n.pc = 0x802A8768; return;
            }
            0x802CFF98 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFF805C)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[8] as u32) as u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[5] = 0xFFFFFFFF80400000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5B8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC5BC)) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                let b_taken = n.r[8] == 0u64;
                n.r[5] = n.r32(n.r[5] as u32) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802CFFDC;
                } else {
                    cur_pc = 0x802CFFC0;
                }
            }
            0x802CFFC0 => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[2] = n.r[4];
                n.r[31] = 0xFFFFFFFF802CFFD4u64;
                n.r[3] = n.r[5];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CFFD4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802CFFF0;
                } else {
                    cur_pc = 0x802CFFDC;
                }
            }
            0x802CFFDC => {
                cyc += 5;
                n.r[8] = 0xFFFFFFFF80400000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC200)) as i32 as i64 as u64;
                n.r[2] = n.r[5];
                n.r[31] = 0xFFFFFFFF802CFFF0u64;
                n.r[3] = n.r[4];
                n.cycles = cyc; n.pc = 0x8029E558; return;
            }
            0x802CFFF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802CFFF8u64;
                n.cycles = cyc; n.pc = 0x802D05D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802cfff8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802CFFF8 => {
                cyc += 19;
                n.r[2] = 0xFFFFFFFF80400000u64;
                n.r[3] = 0xFFFFFFFF80400000u64;
                n.r[4] = 0xFFFFFFFF80400000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xFFFFC5A8)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0xFFFFC5AC)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC5B0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[4] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x6460)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[7] = 0x1u64;
                n.r[8] = 0x7u64;
                n.r[9] = n.r16((n.r[28] as u32).wrapping_add(0x76)) as i16 as i64 as u64;
                n.r[10] = 0x96u64;
                n.r[11] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802D0044u64;
                n.r[24] = 0xFu64;
                n.cycles = cyc; n.pc = 0x8029A800; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

