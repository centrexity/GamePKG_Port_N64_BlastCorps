// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x802BEFBC {
            if v_pc < 0x802BE810 {
                if v_pc < 0x802BE444 {
                    if v_pc < 0x802BE1F4 {
                        if v_pc >= 0x802BE028 && v_pc <= 0x802BE08C { f_802be028(n); }
                        else                         if v_pc >= 0x802BE0CC && v_pc <= 0x802BE14C { f_802be0cc(n); }
                        else                         if v_pc >= 0x802BE160 && v_pc <= 0x802BE1E0 { f_802be160(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BE1F4 && v_pc <= 0x802BE280 { f_802be1f4(n); }
                        else                         if v_pc >= 0x802BE28C && v_pc <= 0x802BE314 { f_802be28c(n); }
                        else                         if v_pc >= 0x802BE320 && v_pc <= 0x802BE394 { f_802be320(n); }
                        else                         if v_pc >= 0x802BE3A4 && v_pc <= 0x802BE430 { f_802be3a4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BE618 {
                        if v_pc >= 0x802BE444 && v_pc <= 0x802BE4C8 { f_802be444(n); }
                        else                         if v_pc >= 0x802BE4D4 && v_pc <= 0x802BE54C { f_802be4d4(n); }
                        else                         if v_pc >= 0x802BE574 && v_pc <= 0x802BE600 { f_802be574(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BE618 && v_pc <= 0x802BE6AC { f_802be618(n); }
                        else                         if v_pc >= 0x802BE6B8 && v_pc <= 0x802BE71C { f_802be6b8(n); }
                        else                         if v_pc >= 0x802BE724 && v_pc <= 0x802BE724 { f_802be724(n); }
                        else                         if v_pc >= 0x802BE77C && v_pc <= 0x802BE804 { f_802be77c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802BEC0C {
                    if v_pc < 0x802BE990 {
                        if v_pc >= 0x802BE810 && v_pc <= 0x802BE888 { f_802be810(n); }
                        else                         if v_pc >= 0x802BE890 && v_pc <= 0x802BE8D8 { f_802be890(n); }
                        else                         if v_pc >= 0x802BE8E4 && v_pc <= 0x802BE980 { f_802be8e4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BE990 && v_pc <= 0x802BE9F8 { f_802be990(n); }
                        else                         if v_pc >= 0x802BEA30 && v_pc <= 0x802BEAC0 { f_802bea30(n); }
                        else                         if v_pc >= 0x802BEAC4 && v_pc <= 0x802BEB58 { f_802beac4(n); }
                        else                         if v_pc >= 0x802BEB60 && v_pc <= 0x802BEC04 { f_802beb60(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BED84 {
                        if v_pc >= 0x802BEC0C && v_pc <= 0x802BEC7C { f_802bec0c(n); }
                        else                         if v_pc >= 0x802BEC84 && v_pc <= 0x802BED08 { f_802bec84(n); }
                        else                         if v_pc >= 0x802BED18 && v_pc <= 0x802BED7C { f_802bed18(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BED84 && v_pc <= 0x802BEDF8 { f_802bed84(n); }
                        else                         if v_pc >= 0x802BEE18 && v_pc <= 0x802BEE88 { f_802bee18(n); }
                        else                         if v_pc >= 0x802BEE90 && v_pc <= 0x802BEF04 { f_802bee90(n); }
                        else                         if v_pc >= 0x802BEF20 && v_pc <= 0x802BEF9C { f_802bef20(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802BF76C {
                if v_pc < 0x802BF3B0 {
                    if v_pc < 0x802BF144 {
                        if v_pc >= 0x802BEFBC && v_pc <= 0x802BF03C { f_802befbc(n); }
                        else                         if v_pc >= 0x802BF044 && v_pc <= 0x802BF09C { f_802bf044(n); }
                        else                         if v_pc >= 0x802BF0C4 && v_pc <= 0x802BF13C { f_802bf0c4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BF144 && v_pc <= 0x802BF1BC { f_802bf144(n); }
                        else                         if v_pc >= 0x802BF1D4 && v_pc <= 0x802BF244 { f_802bf1d4(n); }
                        else                         if v_pc >= 0x802BF264 && v_pc <= 0x802BF310 { f_802bf264(n); }
                        else                         if v_pc >= 0x802BF314 && v_pc <= 0x802BF3A8 { f_802bf314(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BF534 {
                        if v_pc >= 0x802BF3B0 && v_pc <= 0x802BF3D8 { f_802bf3b0(n); }
                        else                         if v_pc >= 0x802BF458 && v_pc <= 0x802BF46C { f_802bf458(n); }
                        else                         if v_pc >= 0x802BF494 && v_pc <= 0x802BF518 { f_802bf494(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BF534 && v_pc <= 0x802BF5A8 { f_802bf534(n); }
                        else                         if v_pc >= 0x802BF5B4 && v_pc <= 0x802BF638 { f_802bf5b4(n); }
                        else                         if v_pc >= 0x802BF644 && v_pc <= 0x802BF6C4 { f_802bf644(n); }
                        else                         if v_pc >= 0x802BF6CC && v_pc <= 0x802BF764 { f_802bf6cc(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x802BFB50 {
                    if v_pc < 0x802BF930 {
                        if v_pc >= 0x802BF76C && v_pc <= 0x802BF80C { f_802bf76c(n); }
                        else                         if v_pc >= 0x802BF810 && v_pc <= 0x802BF858 { f_802bf810(n); }
                        else                         if v_pc >= 0x802BF898 && v_pc <= 0x802BF928 { f_802bf898(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BF930 && v_pc <= 0x802BF95C { f_802bf930(n); }
                        else                         if v_pc >= 0x802BF978 && v_pc <= 0x802BFA14 { f_802bf978(n); }
                        else                         if v_pc >= 0x802BFA1C && v_pc <= 0x802BFAAC { f_802bfa1c(n); }
                        else                         if v_pc >= 0x802BFAB0 && v_pc <= 0x802BFB14 { f_802bfab0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x802BFDAC {
                        if v_pc >= 0x802BFB50 && v_pc <= 0x802BFBA0 { f_802bfb50(n); }
                        else                         if v_pc >= 0x802BFBF4 && v_pc <= 0x802BFC98 { f_802bfbf4(n); }
                        else                         if v_pc >= 0x802BFC9C && v_pc <= 0x802BFCCC { f_802bfc9c(n); }
                        else                         if v_pc >= 0x802BFD1C && v_pc <= 0x802BFD8C { f_802bfd1c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x802BFDAC && v_pc <= 0x802BFE28 { f_802bfdac(n); }
                        else                         if v_pc >= 0x802BFE30 && v_pc <= 0x802BFEAC { f_802bfe30(n); }
                        else                         if v_pc >= 0x802BFEE4 && v_pc <= 0x802BFF58 { f_802bfee4(n); }
                        else                         if v_pc >= 0x802BFF6C && v_pc <= 0x802BFFF0 { f_802bff6c(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802BE028 || nxt > 0x802BFFF0 { return; }
    }
}

pub fn f_802be028(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE028 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BE028); return;
            }
            0x802BE02C => {
                cyc += 6;
                n.divu(n.r[14] as u32, n.r[15] as u32);
                n.r[14] = n.lo;
                n.r[14] = n.lo;
                n.w8((n.r[9] as u32).wrapping_add(0x5), n.r[14] as u8);
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802BE048;
                } else {
                    cur_pc = 0x802BE044;
                }
            }
            0x802BE044 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BE044); return;
            }
            0x802BE048 => {
                cyc += 4;
                n.r[15] = n.hi;
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[15] as u32);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE1E0; return;
                } else {
                    cur_pc = 0x802BE058;
                }
            }
            0x802BE058 => {
                cyc += 3;
                n.r[1] = if (n.r[30] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[30] as i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802BE06C;
                } else {
                    cur_pc = 0x802BE064;
                }
            }
            0x802BE064 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE0FC; return;
                } else {
                    cur_pc = 0x802BE06C;
                }
            }
            0x802BE06C => {
                cyc += 5;
                n.r[13] = 0xFFFu64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[30] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BE088;
                } else {
                    cur_pc = 0x802BE080;
                }
            }
            0x802BE080 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[30] as u32)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BE08C;
                } else {
                    cur_pc = 0x802BE088;
                }
            }
            0x802BE088 => {
                cyc += 2;
                n.r[15] = ((n.r[30] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BE08C;
            }
            0x802BE08C => {
                cyc += 16;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.multu(n.r[15] as u32, n.r[13] as u32);
                n.r[13] = 0xFFu64;
                n.r[15] = n.lo;
                n.multu(n.r[15] as u32, n.r[13] as u32);
                n.r[15] = n.lo;
                n.divu(n.r[15] as u32, n.r[14] as u32);
                n.r[15] = n.lo;
                n.r[15] = n.lo;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE0D0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BE0CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be0cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE0CC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BE0CC); return;
            }
            0x802BE0D0 => {
                cyc += 7;
                n.divu(n.r[15] as u32, n.r[13] as u32);
                n.r[15] = n.lo;
                n.r[14] = n.lo;
                n.r[15] = n.hi;
                n.w8((n.r[9] as u32).wrapping_add(0x5), n.r[14] as u8);
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802BE0F0;
                } else {
                    cur_pc = 0x802BE0EC;
                }
            }
            0x802BE0EC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BE0EC); return;
            }
            0x802BE0F0 => {
                cyc += 3;
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[15] as u32);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE1E0; return;
                } else {
                    cur_pc = 0x802BE0FC;
                }
            }
            0x802BE0FC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[9] as u32).wrapping_add(0x5), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE1E0; return;
                } else {
                    cur_pc = 0x802BE104;
                }
            }
            0x802BE104 => {
                cyc += 4;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[9] as u32).wrapping_add(0x5), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE1E0; return;
                } else {
                    cur_pc = 0x802BE114;
                }
            }
            0x802BE114 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x49D8)) as i32 as i64 as u64;
                n.r[13] = n.r64(n.r[12] as u32);
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as u64;
                n.r[13] = ((n.r[13] as u32) >> 4) as i32 as i64 as u64;
                n.r[14] = n.r[13];
                n.divu(n.r[14] as u32, n.r[11] as u32);
                n.r[14] = n.lo;
                n.r[14] = n.hi;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x802BE144;
                } else {
                    cur_pc = 0x802BE140;
                }
            }
            0x802BE140 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BE140); return;
            }
            0x802BE144 => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE1E0; return;
                } else {
                    cur_pc = 0x802BE14C;
                }
            }
            0x802BE14C => {
                cyc += 5;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[13] = ((n.r[13] as u32) >> 8) as i32 as i64 as u64;
                n.divu(n.r[13] as u32, n.r[11] as u32);
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE164; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BE160; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be160(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE160 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BE160); return;
            }
            0x802BE164 => {
                cyc += 5;
                n.r[13] = n.lo;
                n.r[11] = n.hi;
                n.w8((n.r[9] as u32).wrapping_add(0x5), n.r[11] as u8);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BE1E0;
                } else {
                    cur_pc = 0x802BE178;
                }
            }
            0x802BE178 => {
                cyc += 5;
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0xE)) as u64;
                n.r[12] = n.r16((n.r[9] as u32).wrapping_add(0xC)) as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[11] != n.r[12];
                if b_taken {
                    cur_pc = 0x802BE1AC;
                } else {
                    cur_pc = 0x802BE18C;
                }
            }
            0x802BE18C => {
                cyc += 5;
                n.r[13] = n.r8((n.r[9] as u32).wrapping_add(0x5)) as u64;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[13] != n.r[11];
                if b_taken {
                    cur_pc = 0x802BE1A4;
                } else {
                    cur_pc = 0x802BE1A0;
                }
            }
            0x802BE1A0 => {
                cyc += 2;
                n.r[13] = 0x0u64;
                cur_pc = 0x802BE1A4;
            }
            0x802BE1A4 => {
                cyc += 3;
                n.w8((n.r[9] as u32).wrapping_add(0x5), n.r[13] as u8);
                n.r[11] = 0x0u64;
                cur_pc = 0x802BE1AC;
            }
            0x802BE1AC => {
                cyc += 12;
                n.r[13] = 0xFFu64;
                n.multu(n.r[11] as u32, n.r[13] as u32);
                n.w16((n.r[9] as u32).wrapping_add(0xE), n.r[11] as u16);
                n.r[11] = n.lo;
                n.divu(n.r[11] as u32, n.r[12] as u32);
                n.r[11] = n.lo;
                n.r[11] = n.lo;
                n.w32((n.r[9] as u32).wrapping_add(0x8), n.r[11] as u32);
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x802BE1E0;
                } else {
                    cur_pc = 0x802BE1DC;
                }
            }
            0x802BE1DC => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BE1DC); return;
            }
            0x802BE1E0 => {
                cyc += 5;
                n.r[11] = n.r8((n.r[9] as u32).wrapping_add(0x4)) as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BDE44; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BE1F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be1f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE1F4 => {
                cyc += 13;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BE228 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[12]);
                n.r[2] = 0xFFFFFFFFFF000000u64;
                cur_pc = 0x802BE24C;
            }
            0x802BE24C => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE3A4; return;
                } else {
                    cur_pc = 0x802BE254;
                }
            }
            0x802BE254 => {
                cyc += 7;
                n.r[3] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFDu64;
                n.w32(n.r[6] as u32, n.r[3] as u32);
                n.r[3] = n.r[3] & n.r[2];
                n.r[3] = ((n.r[3] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[3] != n.r[1];
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE394; return;
                } else {
                    cur_pc = 0x802BE270;
                }
            }
            0x802BE270 => {
                cyc += 3;
                n.r[11] = n.r[9];
                n.r[12] = n.r[10];
                cur_pc = 0x802BE278;
            }
            0x802BE278 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE394; return;
                } else {
                    cur_pc = 0x802BE280;
                }
            }
            0x802BE280 => {
                cyc += 3;
                n.r[7] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                let b_taken = n.r[4] == n.r[7];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE2A0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BE28C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be28c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE28C => {
                cyc += 5;
                n.r[7] = n.r8((n.r[11] as u32).wrapping_add(0x4)) as u64;
                n.r[7] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE278; return;
                } else {
                    cur_pc = 0x802BE2A0;
                }
            }
            0x802BE2A0 => {
                cyc += 3;
                n.r[7] = n.r8((n.r[11] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE37C; return;
                } else {
                    cur_pc = 0x802BE2AC;
                }
            }
            0x802BE2AC => {
                cyc += 3;
                n.r[7] = n.r8((n.r[11] as u32).wrapping_add(0x5)) as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x802BE2C4;
                } else {
                    cur_pc = 0x802BE2B8;
                }
            }
            0x802BE2B8 => {
                cyc += 4;
                n.r[3] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802BE2C4;
            }
            0x802BE2C4 => {
                cyc += 6;
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[4] = n.r8((n.r[11] as u32).wrapping_add(0x4)) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[7];
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BE2E0;
                } else {
                    cur_pc = 0x802BE2DC;
                }
            }
            0x802BE2DC => {
                cyc += 2;
                n.r[7] = 0x0u64;
                cur_pc = 0x802BE2E0;
            }
            0x802BE2E0 => {
                cyc += 7;
                n.r[3] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFDu64;
                n.w32(n.r[6] as u32, n.r[3] as u32);
                n.r[3] = n.r[3] & n.r[2];
                n.r[3] = ((n.r[3] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[3] == n.r[1];
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BE30C;
                } else {
                    cur_pc = 0x802BE2FC;
                }
            }
            0x802BE2FC => {
                cyc += 4;
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BE2E0; return; }
                    cur_pc = 0x802BE2E0;
                } else {
                    cur_pc = 0x802BE30C;
                }
            }
            0x802BE30C => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE320; return;
                } else {
                    cur_pc = 0x802BE314;
                }
            }
            0x802BE314 => {
                cyc += 4;
                n.r[3] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BE320; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be320(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE320 => {
                cyc += 4;
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BE32C;
            }
            0x802BE32C => {
                cyc += 6;
                n.r[3] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFAu64;
                n.r[4] = n.r[3] & n.r[2];
                n.r[4] = ((n.r[4] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BE35C;
                } else {
                    cur_pc = 0x802BE344;
                }
            }
            0x802BE344 => {
                cyc += 6;
                n.w32(n.r[6] as u32, n.r[3] as u32);
                n.r[3] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[6] as u32).wrapping_sub(0x4), n.r[3] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BE32C; return; }
                    cur_pc = 0x802BE32C;
                } else {
                    cur_pc = 0x802BE35C;
                }
            }
            0x802BE35C => {
                cyc += 8;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = n.r[3] | n.r[7];
                n.w32((n.r[6] as u32).wrapping_sub(0x8), n.r[3] as u32);
                n.r[7] = n.r32((n.r[15] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[6] as u32).wrapping_sub(0x4), n.r[7] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE24C; return;
                } else {
                    cur_pc = 0x802BE37C;
                }
            }
            0x802BE37C => {
                cyc += 3;
                n.r[7] = n.r8((n.r[11] as u32).wrapping_add(0x5)) as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x802BE394;
                } else {
                    cur_pc = 0x802BE388;
                }
            }
            0x802BE388 => {
                cyc += 4;
                n.r[7] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802BE394;
            }
            0x802BE394 => {
                cyc += 4;
                n.w32((n.r[6] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE24C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BE3A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be3a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE3A4 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BE3C8 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[12]);
                n.r[2] = 0xFFFFFFFFFF000000u64;
                cur_pc = 0x802BE3F0;
            }
            0x802BE3F0 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[16];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE54C; return;
                } else {
                    cur_pc = 0x802BE3F8;
                }
            }
            0x802BE3F8 => {
                cyc += 7;
                n.r[3] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFDu64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[3] = n.r[3] & n.r[2];
                n.r[3] = ((n.r[3] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[3] != n.r[1];
                n.r[6] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE53C; return;
                } else {
                    cur_pc = 0x802BE414;
                }
            }
            0x802BE414 => {
                cyc += 3;
                n.r[11] = n.r[9];
                n.r[12] = n.r[10];
                cur_pc = 0x802BE41C;
            }
            0x802BE41C => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE53C; return;
                } else {
                    cur_pc = 0x802BE424;
                }
            }
            0x802BE424 => {
                cyc += 3;
                n.r[7] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                let b_taken = n.r[6] == n.r[7];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE444; return;
                } else {
                    cur_pc = 0x802BE430;
                }
            }
            0x802BE430 => {
                cyc += 5;
                n.r[7] = n.r8((n.r[11] as u32).wrapping_add(0x4)) as u64;
                n.r[7] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BE41C; return; }
                    cur_pc = 0x802BE41C;
                } else {
                    n.cycles = cyc; n.pc = 0x802BE444; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be444(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE444 => {
                cyc += 3;
                n.r[7] = n.r8((n.r[11] as u32).wrapping_add(0x7)) as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE524; return;
                } else {
                    cur_pc = 0x802BE450;
                }
            }
            0x802BE450 => {
                cyc += 4;
                n.r[7] = n.r8((n.r[11] as u32).wrapping_add(0x5)) as u64;
                n.r[4] = n.r[6];
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x802BE46C;
                } else {
                    cur_pc = 0x802BE460;
                }
            }
            0x802BE460 => {
                cyc += 4;
                n.r[3] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802BE46C;
            }
            0x802BE46C => {
                cyc += 6;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[4] = n.r8((n.r[11] as u32).wrapping_add(0x4)) as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[7];
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BE488;
                } else {
                    cur_pc = 0x802BE484;
                }
            }
            0x802BE484 => {
                cyc += 2;
                n.r[7] = 0x0u64;
                cur_pc = 0x802BE488;
            }
            0x802BE488 => {
                cyc += 7;
                n.r[3] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFDu64;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[3] = n.r[3] & n.r[2];
                n.r[3] = ((n.r[3] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[3] == n.r[1];
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BE4B4;
                } else {
                    cur_pc = 0x802BE4A4;
                }
            }
            0x802BE4A4 => {
                cyc += 4;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BE488; return; }
                    cur_pc = 0x802BE488;
                } else {
                    cur_pc = 0x802BE4B4;
                }
            }
            0x802BE4B4 => {
                cyc += 2;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x802BE4C8;
                } else {
                    cur_pc = 0x802BE4BC;
                }
            }
            0x802BE4BC => {
                cyc += 4;
                n.r[3] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[3] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802BE4C8;
            }
            0x802BE4C8 => {
                cyc += 4;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[4] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BE4D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be4d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE4D4 => {
                cyc += 6;
                n.r[3] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[1] = 0xFAu64;
                n.r[4] = n.r[3] & n.r[2];
                n.r[4] = ((n.r[4] as u32) >> 24) as i32 as i64 as u64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BE504;
                } else {
                    cur_pc = 0x802BE4EC;
                }
            }
            0x802BE4EC => {
                cyc += 6;
                n.w32(n.r[8] as u32, n.r[3] as u32);
                n.r[3] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_sub(0x4), n.r[3] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BE4D4; return; }
                    cur_pc = 0x802BE4D4;
                } else {
                    cur_pc = 0x802BE504;
                }
            }
            0x802BE504 => {
                cyc += 8;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[3] = n.r[3] | n.r[7];
                n.w32((n.r[8] as u32).wrapping_sub(0x8), n.r[3] as u32);
                n.r[7] = n.r32((n.r[15] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[8] as u32).wrapping_sub(0x4), n.r[7] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE3F0; return;
                } else {
                    cur_pc = 0x802BE524;
                }
            }
            0x802BE524 => {
                cyc += 3;
                n.r[7] = n.r8((n.r[11] as u32).wrapping_add(0x5)) as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x802BE53C;
                } else {
                    cur_pc = 0x802BE530;
                }
            }
            0x802BE530 => {
                cyc += 4;
                n.r[7] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802BE53C;
            }
            0x802BE53C => {
                cyc += 4;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[6] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE3F0; return;
                } else {
                    cur_pc = 0x802BE54C;
                }
            }
            0x802BE54C => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be574(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE574 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[12]);
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x70), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[23]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[24]);
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x3964)) as i32 as i64 as u64;
                n.r[18] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[18] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32(n.r[12] as u32, n.r[13] as u32);
                n.r[13] = ((n.r[2] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[8] as u32) as u64;
                n.r[9] = n.r16(n.r[9] as u32) as i16 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[9] as u32);
                n.r[15] = n.lo;
                let b_taken = (n.r[15] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802BE600;
                } else {
                    cur_pc = 0x802BE5F8;
                }
            }
            0x802BE5F8 => {
                cyc += 3;
                n.r[9] = 0xFFFu64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BE600;
            }
            0x802BE600 => {
                cyc += 6;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[9] as u32) as u64;
                n.multu(n.r[8] as u32, n.r[9] as u32);
                n.r[16] = n.lo;
                let b_taken = (n.r[16] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE620; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BE618; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be618(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE618 => {
                cyc += 3;
                n.r[9] = 0xFFFu64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BE620;
            }
            0x802BE620 => {
                cyc += 6;
                n.r[9] = ((n.r[13] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[9] as u32) as u64;
                n.multu(n.r[8] as u32, n.r[9] as u32);
                n.r[17] = n.lo;
                let b_taken = (n.r[17] as i64) >= 0;
                if b_taken {
                    cur_pc = 0x802BE640;
                } else {
                    cur_pc = 0x802BE638;
                }
            }
            0x802BE638 => {
                cyc += 3;
                n.r[9] = 0xFFFu64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BE640;
            }
            0x802BE640 => {
                cyc += 16;
                n.r[13] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r[18];
                n.r[20] = n.r32((n.r[13] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[20] = n.r16(n.r[13] as u32) as u64;
                n.r[23] = n.r16((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[24] = n.r16((n.r[13] as u32).wrapping_add(0x4)) as u64;
                n.r[20] = ((n.r[20] as u32) << 16) as i32 as i64 as u64;
                n.r[23] = ((n.r[23] as u32) << 16) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = (0u32.wrapping_sub(n.r[20] as u32)) as i32 as i64 as u64;
                n.r[9] = (0u32.wrapping_sub(n.r[23] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BE680u64;
                n.r[10] = (0u32.wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACA60; return;
            }
            0x802BE680 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[15];
                n.r[31] = 0xFFFFFFFF802BE690u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x38D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACBDC; return;
            }
            0x802BE690 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802BE69Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x38D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x802BE69C => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[16];
                n.r[31] = 0xFFFFFFFF802BE6ACu64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x38D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACAC4; return;
            }
            0x802BE6AC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802BE6B8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x38D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be6b8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE6B8 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[17];
                n.r[31] = 0xFFFFFFFF802BE6C8u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x38D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACB50; return;
            }
            0x802BE6C8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802BE6D4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x38D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x802BE6D4 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r[20];
                n.r[9] = n.r[23];
                n.r[10] = n.r[24];
                n.r[31] = 0xFFFFFFFF802BE6ECu64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x38D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACA60; return;
            }
            0x802BE6EC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802BE6F8u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x38D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x802BE6F8 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[8] = 0x0u64;
                n.r[9] = n.r[22];
                n.r[10] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BE710u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x38D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACA60; return;
            }
            0x802BE710 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802BE71Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x38D0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802ACCCC; return;
            }
            0x802BE71C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BE724u64;
                n.cycles = cyc; n.pc = 0x802AC8CC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be724(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE724 => {
                cyc += 22;
                n.r[8] = 0xFFFFFFFF80000000u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[21] = ((n.r[18] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x70));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be77c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE77C => {
                cyc += 27;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7802), 0u64 as u8);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[15]);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7803), 0u64 as u8);
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x77F8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7807), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x77F4), n.r[15] as u32);
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[24]);
                n.r[31] = 0xFFFFFFFF802BE7E8u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780F), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802BFEE4; return;
            }
            0x802BE7E8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BE7F0u64;
                n.cycles = cyc; n.pc = 0x802BE9F8; return;
            }
            0x802BE7F0 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803A0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x7300)) as i32 as i64 as u64;
                cur_pc = 0x802BE7F8;
            }
            0x802BE7F8 => {
                cyc += 3;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x10)) as u64;
                let b_taken = n.r[16] != n.r[24];
                if b_taken {
                    n.r[15] = ((n.r[15] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BE7F8; return; }
                    cur_pc = 0x802BE7F8;
                } else {
                    cur_pc = 0x802BE804;
                }
            }
            0x802BE804 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[15] as u32).wrapping_add(0x11)) as i8 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE898; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BE810; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be810(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE810 => {
                cyc += 10;
                n.r[12] = 0xFFFFFFFF803F0000u64;
                n.r[11] = 0xFFFFFFFF803F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x7654)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[3] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[15] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[12] = n.r32(n.r[12] as u32) as i32 as i64 as u64;
                cur_pc = 0x802BE834;
            }
            0x802BE834 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[12];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE898; return;
                } else {
                    cur_pc = 0x802BE83C;
                }
            }
            0x802BE83C => {
                cyc += 5;
                n.r[6] = n.r32((n.r[11] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[11] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BE850u64;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029CFA4; return;
            }
            0x802BE850 => {
                cyc += 2;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE890; return;
                } else {
                    cur_pc = 0x802BE858;
                }
            }
            0x802BE858 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[11] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x802BE878;
                } else {
                    cur_pc = 0x802BE868;
                }
            }
            0x802BE868 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BE870u64;
                n.cycles = cyc; n.pc = 0x802BD8C8; return;
            }
            0x802BE870 => {
                cyc += 2;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE890; return;
                } else {
                    cur_pc = 0x802BE878;
                }
            }
            0x802BE878 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BE880u64;
                n.cycles = cyc; n.pc = 0x802BE944; return;
            }
            0x802BE880 => {
                cyc += 2;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE890; return;
                } else {
                    cur_pc = 0x802BE888;
                }
            }
            0x802BE888 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BE890u64;
                n.cycles = cyc; n.pc = 0x802BEADC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be890(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE890 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFC)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE834; return;
                } else {
                    cur_pc = 0x802BE898;
                }
            }
            0x802BE898 => {
                cyc += 3;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BE8AC;
                } else {
                    cur_pc = 0x802BE8A4;
                }
            }
            0x802BE8A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BE8ACu64;
                n.cycles = cyc; n.pc = 0x802BCC48; return;
            }
            0x802BE8AC => {
                cyc += 5;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7410)) as i32 as i64 as u64;
                n.r[2] = n.r16(n.r[2] as u32) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802BE8D8;
                } else {
                    cur_pc = 0x802BE8C0;
                }
            }
            0x802BE8C0 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7412)) as i32 as i64 as u64;
                n.r[2] = n.r16(n.r[2] as u32) as u64;
                n.r[1] = 0xFFFu64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE8E4; return;
                } else {
                    cur_pc = 0x802BE8D8;
                }
            }
            0x802BE8D8 => {
                cyc += 4;
                n.r[6] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7425), n.r[6] as u8);
                n.cycles = cyc; n.pc = 0x802BE8E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be8e4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE8E4 => {
                cyc += 24;
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x7802)) as i8 as i64 as u64;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.w8((n.r[28] as u32).wrapping_add(0x9C), n.r[6] as u8);
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x7803)) as i8 as i64 as u64;
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[9] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.w8((n.r[28] as u32).wrapping_add(0x9D), n.r[6] as u8);
                n.r[6] = 0xFFFFFFFF803F0000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x7807)) as i8 as i64 as u64;
                n.r[10] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.w8((n.r[28] as u32).wrapping_add(0x9E), n.r[6] as u8);
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BE944 => {
                cyc += 15;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.r[3] = n.r32((n.r[11] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[2] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x38u64;
                n.r[25] = 0x0u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x59F0)) as i32 as i64 as u64;
                let b_taken = n.r[3] == n.r[1];
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE9D8; return;
                } else {
                    cur_pc = 0x802BE980;
                }
            }
            0x802BE980 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE9D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BE990; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802be990(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BE990 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_sub(0xC)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFu64;
                let b_taken = n.r[4] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BE9A8;
                } else {
                    cur_pc = 0x802BE9A0;
                }
            }
            0x802BE9A0 => {
                cyc += 2;
                let b_taken = n.r[4] != n.r[5];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE980; return;
                } else {
                    cur_pc = 0x802BE9A8;
                }
            }
            0x802BE9A8 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_sub(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[4] == n.r[3];
                if b_taken {
                    cur_pc = 0x802BE9BC;
                } else {
                    cur_pc = 0x802BE9B4;
                }
            }
            0x802BE9B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE980; return;
                } else {
                    cur_pc = 0x802BE9BC;
                }
            }
            0x802BE9BC => {
                cyc += 6;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[6] = ((n.r[6] as u32) << (n.r[24] as u32 & 31)) as i32 as i64 as u64;
                n.r[4] = n.r[4] & n.r[6];
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BE980; return;
                } else {
                    cur_pc = 0x802BE9D4;
                }
            }
            0x802BE9D4 => {
                cyc += 2;
                n.r[25] = 0x1u64;
                cur_pc = 0x802BE9D8;
            }
            0x802BE9D8 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BE9F8 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x3960)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3910)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bea30(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BEA30 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x3960)) as i32 as i64 as u64;
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[25] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32(n.r[2] as u32, n.r[3] as u32);
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BEA70 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x3960)) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[15] = 0x0u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3910)) as i32 as i64 as u64;
                cur_pc = 0x802BEA9C;
            }
            0x802BEA9C => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[2];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEAC4; return;
                } else {
                    cur_pc = 0x802BEAA4;
                }
            }
            0x802BEAA4 => {
                cyc += 4;
                n.r[4] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[25];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BEA9C; return; }
                    cur_pc = 0x802BEA9C;
                } else {
                    cur_pc = 0x802BEAB4;
                }
            }
            0x802BEAB4 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[3] as u32).wrapping_sub(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[4] != n.r[11];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BEA9C; return; }
                    cur_pc = 0x802BEA9C;
                } else {
                    cur_pc = 0x802BEAC0;
                }
            }
            0x802BEAC0 => {
                cyc += 2;
                n.r[15] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802BEAC4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802beac4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BEAC4 => {
                cyc += 6;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BEADC => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[12]);
                n.r[25] = n.r[11];
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.r[11] = ((n.r[2] as i32) >> 2) as i64 as u64;
                n.r[12] = ((n.r[3] as i32) >> 2) as i64 as u64;
                n.r[13] = ((n.r[4] as i32) >> 2) as i64 as u64;
                n.r[14] = ((n.r[5] as i32) >> 2) as i64 as u64;
                n.r[16] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BEB1C;
            }
            0x802BEB1C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEB88; return;
                } else {
                    cur_pc = 0x802BEB24;
                }
            }
            0x802BEB24 => {
                cyc += 3;
                n.r[6] = n.r8((n.r[16] as u32).wrapping_add(0x51)) as u64;
                let b_taken = n.r[6] == 0u64;
                if b_taken {
                    n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BEB1C; return; }
                    cur_pc = 0x802BEB1C;
                } else {
                    cur_pc = 0x802BEB30;
                }
            }
            0x802BEB30 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEB38u64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x802BEB38 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEB80; return;
                } else {
                    cur_pc = 0x802BEB40;
                }
            }
            0x802BEB40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEB48u64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x802BEB48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEB50u64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x802BEB50 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEB78; return;
                } else {
                    cur_pc = 0x802BEB58;
                }
            }
            0x802BEB58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEB60u64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802beb60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BEB60 => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802BEB78;
                } else {
                    cur_pc = 0x802BEB68;
                }
            }
            0x802BEB68 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEB70u64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x802BEB70 => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x802BEB80;
                } else {
                    cur_pc = 0x802BEB78;
                }
            }
            0x802BEB78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEB80u64;
                n.cycles = cyc; n.pc = 0x802BEBB0; return;
            }
            0x802BEB80 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEB1C; return;
                } else {
                    cur_pc = 0x802BEB88;
                }
            }
            0x802BEB88 => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BEBB0 => {
                cyc += 18;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[28]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[30]);
                n.r[28] = 0xFFFFFFFF803A0000u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[20]);
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x6B30)) as i32 as i64 as u64;
                n.r[30] = 0x0u64;
                cur_pc = 0x802BEBF4;
            }
            0x802BEBF4 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x13)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEF5C; return;
                } else {
                    cur_pc = 0x802BEC04;
                }
            }
            0x802BEC04 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.r[28] = ((n.r[28] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BEBF4; return; }
                    cur_pc = 0x802BEBF4;
                } else {
                    n.cycles = cyc; n.pc = 0x802BEC0C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bec0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BEC0C => {
                cyc += 3;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[2] != n.r[24];
                if b_taken {
                    n.r[28] = ((n.r[28] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    n.cycles = cyc; n.pc = 0x802BEBF4; return;
                } else {
                    cur_pc = 0x802BEC18;
                }
            }
            0x802BEC18 => {
                cyc += 11;
                n.r[11] = n.r32(n.r[28] as u32) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[28] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[28] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[28] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[30] = ((n.r[30] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as i32) >> 2) as i64 as u64;
                n.r[12] = ((n.r[12] as i32) >> 2) as i64 as u64;
                n.r[13] = ((n.r[13] as i32) >> 2) as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BEC44u64;
                n.r[14] = ((n.r[14] as i32) >> 2) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029C160; return;
            }
            0x802BEC44 => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEBF4; return;
                } else {
                    cur_pc = 0x802BEC4C;
                }
            }
            0x802BEC4C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEC54u64;
                n.cycles = cyc; n.pc = 0x8029C0DC; return;
            }
            0x802BEC54 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEC5Cu64;
                n.cycles = cyc; n.pc = 0x8029BF64; return;
            }
            0x802BEC5C => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEC84; return;
                } else {
                    cur_pc = 0x802BEC64;
                }
            }
            0x802BEC64 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEC6Cu64;
                n.cycles = cyc; n.pc = 0x8029BD0C; return;
            }
            0x802BEC6C => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEC84; return;
                } else {
                    cur_pc = 0x802BEC74;
                }
            }
            0x802BEC74 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEC7Cu64;
                n.cycles = cyc; n.pc = 0x8029BEE4; return;
            }
            0x802BEC7C => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEBF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BEC84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bec84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BEC84 => {
                cyc += 3;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BECA0;
                } else {
                    cur_pc = 0x802BEC90;
                }
            }
            0x802BEC90 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x7F98)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x77F8), n.r[11] as u32);
                cur_pc = 0x802BECA0;
            }
            0x802BECA0 => {
                cyc += 3;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BED00;
                } else {
                    cur_pc = 0x802BECAC;
                }
            }
            0x802BECAC => {
                cyc += 5;
                n.r[11] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BED00;
                } else {
                    cur_pc = 0x802BECC0;
                }
            }
            0x802BECC0 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[25] as u32).wrapping_add(0xEB)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x802BED00;
                } else {
                    cur_pc = 0x802BECCC;
                }
            }
            0x802BECCC => {
                cyc += 4;
                n.r[11] = n.r32((n.r[25] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BED00;
                } else {
                    cur_pc = 0x802BECDC;
                }
            }
            0x802BECDC => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x468C)) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[25];
                if b_taken {
                    cur_pc = 0x802BED00;
                } else {
                    cur_pc = 0x802BECEC;
                }
            }
            0x802BECEC => {
                cyc += 6;
                n.r[11] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x468F), n.r[11] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x468C), n.r[25] as u32);
                cur_pc = 0x802BED00;
            }
            0x802BED00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BED08u64;
                n.cycles = cyc; n.pc = 0x802BEF9C; return;
            }
            0x802BED08 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803C0000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x18C8)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEF60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BED18; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bed18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BED18 => {
                cyc += 3;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFFFFEC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BED24u64;
                n.r[11] = n.r16((n.r[16] as u32).wrapping_add(0x52)) as u64;
                n.cycles = cyc; n.pc = 0x802BCCD4; return;
            }
            0x802BED24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BED2Cu64;
                n.cycles = cyc; n.pc = 0x802BEA70; return;
            }
            0x802BED2C => {
                cyc += 2;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEED8; return;
                } else {
                    cur_pc = 0x802BED34;
                }
            }
            0x802BED34 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7800)) as u64;
                let b_taken = n.r[15] != 0u64;
                n.r[1] = 0xFFu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BED84; return;
                } else {
                    cur_pc = 0x802BED44;
                }
            }
            0x802BED44 => {
                cyc += 2;
                let b_taken = n.r[24] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BED84; return;
                } else {
                    cur_pc = 0x802BED4C;
                }
            }
            0x802BED4C => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x7812)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x802BED74;
                } else {
                    cur_pc = 0x802BED5C;
                }
            }
            0x802BED5C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BED64u64;
                n.cycles = cyc; n.pc = 0x802BEFF4; return;
            }
            0x802BED64 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x780C)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BED84; return;
                } else {
                    cur_pc = 0x802BED74;
                }
            }
            0x802BED74 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BED7Cu64;
                n.cycles = cyc; n.pc = 0x802BCDE0; return;
            }
            0x802BED7C => {
                cyc += 2;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEED8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BED84; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bed84(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BED84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BED8Cu64;
                n.cycles = cyc; n.pc = 0x802BEA30; return;
            }
            0x802BED8C => {
                cyc += 4;
                n.r[15] = n.r32((n.r[25] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x38u64;
                let b_taken = n.r[15] != n.r[1];
                if b_taken {
                    cur_pc = 0x802BEDB8;
                } else {
                    cur_pc = 0x802BED9C;
                }
            }
            0x802BED9C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    cur_pc = 0x802BEDB0;
                } else {
                    cur_pc = 0x802BEDA4;
                }
            }
            0x802BEDA4 => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7805), n.r[15] as u8);
                cur_pc = 0x802BEDB0;
            }
            0x802BEDB0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = 0x0u64;
                if b_taken {
                    cur_pc = 0x802BEDC8;
                } else {
                    cur_pc = 0x802BEDB8;
                }
            }
            0x802BEDB8 => {
                cyc += 4;
                n.r[15] = n.r16((n.r[28] as u32).wrapping_add(0x10)) as u64;
                n.r[28] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BEDC8u64;
                n.r[28] = n.r8((n.r[28] as u32).wrapping_add(0x4)) as u64;
                n.cycles = cyc; n.pc = 0x802BFF6C; return;
            }
            0x802BEDC8 => {
                cyc += 8;
                n.r[28] = 0xFFFFFFFF802F0000u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8BE4)) as i32 as i64 as u64;
                n.r[12] = 0xAu64;
                n.w8(n.r[28] as u32, n.r[12] as u8);
                n.r[28] = 0xFFFFFFFF802F0000u64;
                n.r[1] = if (n.r[15] as i64) < (501i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[28] = ((n.r[28] as u32).wrapping_add(0xFFFF8BE8)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BEDF0;
                } else {
                    cur_pc = 0x802BEDE8;
                }
            }
            0x802BEDE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32(n.r[28] as u32, n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x802BEDF8;
                } else {
                    cur_pc = 0x802BEDF0;
                }
            }
            0x802BEDF0 => {
                cyc += 3;
                n.r[12] = 0x1F4u64;
                n.w32(n.r[28] as u32, n.r[12] as u32);
                cur_pc = 0x802BEDF8;
            }
            0x802BEDF8 => {
                cyc += 8;
                n.r[28] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[28] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (100i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEE1C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BEE18; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bee18(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BEE18 => {
                cyc += 2;
                n.r[13] = 0x64u64;
                cur_pc = 0x802BEE1C;
            }
            0x802BEE1C => {
                cyc += 4;
                n.w8(n.r[12] as u32, n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[31] = 0xFFFFFFFF802BEE2Cu64;
                n.w16((n.r[1] as u32).wrapping_add(0x77FE), n.r[15] as u16);
                n.cycles = cyc; n.pc = 0x802BF898; return;
            }
            0x802BEE2C => {
                cyc += 3;
                n.r[1] = 0x64u64;
                let b_taken = n.r[13] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEED8; return;
                } else {
                    cur_pc = 0x802BEE38;
                }
            }
            0x802BEE38 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEE40u64;
                n.cycles = cyc; n.pc = 0x802BF1F0; return;
            }
            0x802BEE40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEE48u64;
                n.cycles = cyc; n.pc = 0x802C1438; return;
            }
            0x802BEE48 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEE50u64;
                n.cycles = cyc; n.pc = 0x802C09B8; return;
            }
            0x802BEE50 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEE58u64;
                n.cycles = cyc; n.pc = 0x802C0E8C; return;
            }
            0x802BEE58 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEE60u64;
                n.cycles = cyc; n.pc = 0x802BF384; return;
            }
            0x802BEE60 => {
                cyc += 11;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8BE4)) as i32 as i64 as u64;
                n.r[5] = 0xFu64;
                n.w8(n.r[12] as u32, n.r[5] as u8);
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFF8BE8)) as i32 as i64 as u64;
                n.r[5] = 0x190u64;
                n.w32(n.r[12] as u32, n.r[5] as u32);
                n.r[12] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BEE88;
            }
            0x802BEE88 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEED8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BEE90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bee90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BEE90 => {
                cyc += 3;
                n.r[14] = n.r16((n.r[12] as u32).wrapping_add(0x52)) as u64;
                let b_taken = n.r[14] != n.r[11];
                if b_taken {
                    cur_pc = 0x802BEEA0;
                } else {
                    cur_pc = 0x802BEE9C;
                }
            }
            0x802BEE9C => {
                cyc += 2;
                n.w8((n.r[12] as u32).wrapping_add(0x51), 0u64 as u8);
                cur_pc = 0x802BEEA0;
            }
            0x802BEEA0 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[12] as u32).wrapping_add(0x57)) as u64;
                let b_taken = n.r[5] != n.r[11];
                if b_taken {
                    cur_pc = 0x802BEED0;
                } else {
                    cur_pc = 0x802BEEAC;
                }
            }
            0x802BEEAC => {
                cyc += 7;
                n.r[5] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[5] = n.r8(n.r[5] as u32) as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BEED0;
                } else {
                    cur_pc = 0x802BEEC8;
                }
            }
            0x802BEEC8 => {
                cyc += 3;
                n.r[5] = 0x1u64;
                n.w8((n.r[12] as u32).wrapping_add(0x51), n.r[5] as u8);
                cur_pc = 0x802BEED0;
            }
            0x802BEED0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEE88; return;
                } else {
                    cur_pc = 0x802BEED8;
                }
            }
            0x802BEED8 => {
                cyc += 7;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7803), n.r[2] as u8);
                n.r[2] = 0xFFFFFFFF803A0000u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x7408)) as i32 as i64 as u64;
                n.r[2] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                cur_pc = 0x802BEEF0;
            }
            0x802BEEF0 => {
                cyc += 3;
                n.r[3] = n.r8(n.r[2] as u32) as i8 as i64 as u64;
                let b_taken = n.r[3] == n.r[30];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEF44; return;
                } else {
                    cur_pc = 0x802BEEFC;
                }
            }
            0x802BEEFC => {
                cyc += 2;
                let b_taken = (n.r[3] as i64) >= 0;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BEEF0; return; }
                    cur_pc = 0x802BEEF0;
                } else {
                    cur_pc = 0x802BEF04;
                }
            }
            0x802BEF04 => {
                cyc += 7;
                n.r[28] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[28] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[12] as u32) as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEF38; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BEF20; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bef20(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BEF20 => {
                cyc += 4;
                n.r[5] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF802BEF30u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7424), n.r[5] as u8);
                n.cycles = cyc; n.pc = 0x802BF264; return;
            }
            0x802BEF30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BEF44;
                } else {
                    cur_pc = 0x802BEF38;
                }
            }
            0x802BEF38 => {
                cyc += 4;
                n.r[5] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7802), n.r[5] as u8);
                cur_pc = 0x802BEF44;
            }
            0x802BEF44 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEF4Cu64;
                n.cycles = cyc; n.pc = 0x802BF668; return;
            }
            0x802BEF4C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BEF54u64;
                n.cycles = cyc; n.pc = 0x802BF534; return;
            }
            0x802BEF54 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BEF60;
                } else {
                    cur_pc = 0x802BEF5C;
                }
            }
            0x802BEF5C => {
                cyc += 2;
                n.r[5] = 0x0u64;
                cur_pc = 0x802BEF60;
            }
            0x802BEF60 => {
                cyc += 15;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[30] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BEF9C => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF802F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x2Du64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BEFE0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BEFBC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802befbc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BEFBC => {
                cyc += 4;
                n.r[2] = n.r32((n.r[25] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = if (n.r[2] as i64) < (231i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[2] as i64) < (234i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x802BEFE0;
                } else {
                    cur_pc = 0x802BEFCC;
                }
            }
            0x802BEFCC => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802BEFE0;
                } else {
                    cur_pc = 0x802BEFD4;
                }
            }
            0x802BEFD4 => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803C0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x18C8), n.r[2] as u8);
                cur_pc = 0x802BEFE0;
            }
            0x802BEFE0 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BEFF4 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF80360000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x4456)) as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                let b_taken = n.r[2] == 0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF018;
                }
            }
            0x802BF018 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF024;
                }
            }
            0x802BF024 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x6u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF02C;
                }
            }
            0x802BF02C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x7u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF034;
                }
            }
            0x802BF034 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF03C;
                }
            }
            0x802BF03C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0xBu64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BF044; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf044(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF044 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x10u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF04C;
                }
            }
            0x802BF04C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x11u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF054;
                }
            }
            0x802BF054 => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                n.r[1] = 0x12u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF05C;
                }
            }
            0x802BF05C => {
                cyc += 2;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF064;
                }
            }
            0x802BF064 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r16((n.r[3] as u32).wrapping_add(0x77FC)) as i16 as i64 as u64;
                n.r[4] = 0x0u64;
                let b_taken = (n.r[3] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802BF088;
                } else {
                    cur_pc = 0x802BF078;
                }
            }
            0x802BF078 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802BF08C;
                } else {
                    cur_pc = 0x802BF080;
                }
            }
            0x802BF080 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[4] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802BF08C;
                } else {
                    cur_pc = 0x802BF088;
                }
            }
            0x802BF088 => {
                cyc += 2;
                n.r[4] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802BF08C;
            }
            0x802BF08C => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x780F)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF09C;
                }
            }
            0x802BF09C => {
                cyc += 10;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780F), n.r[2] as u8);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r32((n.r[2] as u32).wrapping_add(0x77F4)) as i32 as i64 as u64;
                n.r[3] = 0xFFFFFFFF80360000u64;
                n.r[3] = n.r32((n.r[3] as u32).wrapping_sub(0x7F98)) as i32 as i64 as u64;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[2] != n.r[3];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BF0C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf0c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF0C4 => {
                cyc += 2;
                let b_taken = n.r[4] == 0u64;
                if b_taken {
                    cur_pc = 0x802BF0DC;
                } else {
                    cur_pc = 0x802BF0CC;
                }
            }
            0x802BF0CC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x780A)) as i8 as i64 as u64;
                let b_taken = n.r[2] == n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1BC; return;
                } else {
                    cur_pc = 0x802BF0DC;
                }
            }
            0x802BF0DC => {
                cyc += 4;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x780B)) as u64;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x802BF128;
                } else {
                    cur_pc = 0x802BF0EC;
                }
            }
            0x802BF0EC => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF80370000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0xC2C)) as u64;
                n.r[5] = 0x0u64;
                let b_taken = (n.r[3] as i64) < 0;
                if b_taken {
                    cur_pc = 0x802BF110;
                } else {
                    cur_pc = 0x802BF100;
                }
            }
            0x802BF100 => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    cur_pc = 0x802BF114;
                } else {
                    cur_pc = 0x802BF108;
                }
            }
            0x802BF108 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802BF114;
                } else {
                    cur_pc = 0x802BF110;
                }
            }
            0x802BF110 => {
                cyc += 2;
                n.r[5] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802BF114;
            }
            0x802BF114 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780E), n.r[5] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780D), 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF16C; return;
                } else {
                    cur_pc = 0x802BF128;
                }
            }
            0x802BF128 => {
                cyc += 5;
                n.r[3] = 0xFFFFFFFF80370000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0xC2C)) as u64;
                n.r[5] = 0x0u64;
                let b_taken = (n.r[3] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF14C; return;
                } else {
                    cur_pc = 0x802BF13C;
                }
            }
            0x802BF13C => {
                cyc += 2;
                let b_taken = n.r[3] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF160; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BF144; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf144(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF144 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[5] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802BF150;
                } else {
                    cur_pc = 0x802BF14C;
                }
            }
            0x802BF14C => {
                cyc += 2;
                n.r[5] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802BF150;
            }
            0x802BF150 => {
                cyc += 4;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = n.r8((n.r[3] as u32).wrapping_add(0x780E)) as u64;
                let b_taken = n.r[5] == n.r[3];
                if b_taken {
                    cur_pc = 0x802BF16C;
                } else {
                    cur_pc = 0x802BF160;
                }
            }
            0x802BF160 => {
                cyc += 4;
                n.r[3] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780D), n.r[3] as u8);
                cur_pc = 0x802BF16C;
            }
            0x802BF16C => {
                cyc += 10;
                n.r[2] = ((n.r[2] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780B), n.r[2] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780A), n.r[4] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780C), 0u64 as u8);
                n.r[1] = 0x14u64;
                let b_taken = n.r[2] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF194;
                }
            }
            0x802BF194 => {
                cyc += 6;
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x780D)) as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780B), 0u64 as u8);
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF1AC;
                }
            }
            0x802BF1AC => {
                cyc += 4;
                n.r[2] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780C), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF1D4; return;
                } else {
                    cur_pc = 0x802BF1BC;
                }
            }
            0x802BF1BC => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780B), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780A), n.r[4] as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x780C), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802BF1D4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf1d4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF1D4 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BF1F0 => {
                cyc += 14;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.r[2] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[6] = 0x1u64;
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BF224;
            }
            0x802BF224 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[4];
                if b_taken {
                    cur_pc = 0x802BF244;
                } else {
                    cur_pc = 0x802BF22C;
                }
            }
            0x802BF22C => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0x12)) as u64;
                let b_taken = n.r[5] != n.r[11];
                if b_taken {
                    n.r[3] = ((n.r[3] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BF224; return; }
                    cur_pc = 0x802BF224;
                } else {
                    cur_pc = 0x802BF238;
                }
            }
            0x802BF238 => {
                cyc += 3;
                n.w8((n.r[3] as u32).wrapping_add(0x13), n.r[6] as u8);
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BF224; return; }
                    cur_pc = 0x802BF224;
                } else {
                    cur_pc = 0x802BF244;
                }
            }
            0x802BF244 => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf264(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF264 => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.r[2] = n.r8((n.r[16] as u32).wrapping_add(0x58)) as u64;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF35C; return;
                } else {
                    cur_pc = 0x802BF294;
                }
            }
            0x802BF294 => {
                cyc += 27;
                n.r[6] = 0xFFFFFFFF803A0000u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_add(0x73F0)) as i32 as i64 as u64;
                n.r[2] = n.r64(n.r[16] as u32);
                n.r[7] = 0xFFFFFFFF803A0000u64;
                n.r[6] = ((n.r[6] as i32) >> 2) as i64 as u64;
                n.dmult(n.r[2] as i64, n.r[6] as i64);
                n.r[7] = n.r32((n.r[7] as u32).wrapping_add(0x73F4)) as i32 as i64 as u64;
                n.r[3] = n.r64((n.r[16] as u32).wrapping_add(0x8));
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[7] = ((n.r[7] as i32) >> 2) as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x73F8)) as i32 as i64 as u64;
                n.r[4] = n.r64((n.r[16] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[16] as u32).wrapping_add(0x18));
                n.r[8] = ((n.r[8] as i32) >> 2) as i64 as u64;
                n.r[2] = n.lo;
                n.dmult(n.r[3] as i64, n.r[7] as i64);
                n.r[7] = n.r8((n.r[16] as u32).wrapping_add(0x55)) as u64;
                n.r[3] = n.lo;
                n.r[2] = n.r[2].wrapping_add(n.r[3]);
                n.r[3] = n.r16((n.r[16] as u32).wrapping_add(0x4C)) as u64;
                n.dmult(n.r[4] as i64, n.r[8] as i64);
                n.r[4] = n.lo;
                n.r[2] = n.r[2].wrapping_add(n.r[4]);
                let b_taken = (n.r[5] as i64) > 0;
                n.r[2] = n.r[2].wrapping_add(n.r[5]);
                if b_taken {
                    cur_pc = 0x802BF310;
                } else {
                    cur_pc = 0x802BF300;
                }
            }
            0x802BF300 => {
                cyc += 2;
                let b_taken = (n.r[2] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF338; return;
                } else {
                    cur_pc = 0x802BF308;
                }
            }
            0x802BF308 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF314; return;
                } else {
                    cur_pc = 0x802BF310;
                }
            }
            0x802BF310 => {
                cyc += 2;
                let b_taken = (n.r[2] as i64) > 0;
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF338; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BF318; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf314(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF314 => {
                cyc += 2;
                n.r[1] = 0x1u64;
                cur_pc = 0x802BF318;
            }
            0x802BF318 => {
                cyc += 3;
                n.r[4] = ((n.r[3] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                let b_taken = n.r[7] == n.r[1];
                n.r[5] = ((n.r[3] as u32).wrapping_add(0xFFFFFC00)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BF354;
                } else {
                    cur_pc = 0x802BF324;
                }
            }
            0x802BF324 => {
                cyc += 3;
                n.r[7] = n.r8((n.r[16] as u32).wrapping_add(0x56)) as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x802BF354;
                } else {
                    cur_pc = 0x802BF330;
                }
            }
            0x802BF330 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x802BF35C;
                } else {
                    cur_pc = 0x802BF338;
                }
            }
            0x802BF338 => {
                cyc += 4;
                n.r[1] = 0x1u64;
                n.r[4] = ((n.r[3] as u32).wrapping_add(0xFFFFFC00)) as i32 as i64 as u64;
                let b_taken = n.r[7] == n.r[1];
                n.r[5] = ((n.r[3] as u32).wrapping_add(0x400)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BF354;
                } else {
                    cur_pc = 0x802BF348;
                }
            }
            0x802BF348 => {
                cyc += 3;
                n.r[7] = n.r8((n.r[16] as u32).wrapping_add(0x56)) as u64;
                let b_taken = n.r[7] == 0u64;
                if b_taken {
                    cur_pc = 0x802BF35C;
                } else {
                    cur_pc = 0x802BF354;
                }
            }
            0x802BF354 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BF35Cu64;
                n.cycles = cyc; n.pc = 0x8029B7CC; return;
            }
            0x802BF35C => {
                cyc += 10;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[6] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[8] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BF384 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[14]);
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[12]);
                n.r[12] = n.r8((n.r[25] as u32).wrapping_add(0xE9)) as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = 0x0u64;
                cur_pc = 0x802BF3A8;
            }
            0x802BF3A8 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF3CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BF3B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf3b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF3B0 => {
                cyc += 5;
                n.r[5] = n.r8(n.r[13] as u32) as u64;
                n.r[1] = 0x64u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[5] != n.r[1];
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF3A8; return;
                } else {
                    cur_pc = 0x802BF3C4;
                }
            }
            0x802BF3C4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF3A8; return;
                } else {
                    cur_pc = 0x802BF3CC;
                }
            }
            0x802BF3CC => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF518; return;
                } else {
                    cur_pc = 0x802BF3D8;
                }
            }
            0x802BF3D8 => {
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
                n.cycles = cyc; n.pc = 0x802BF458; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf458(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF458 => {
                cyc += 6;
                n.r[8] = n.r8((n.r[25] as u32).wrapping_add(0xE8)) as u64;
                n.r[4] = n.r32((n.r[25] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[25] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[25] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x802BF46C;
            }
            0x802BF46C => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) >> 5) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) >> 5) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x6)) as u64;
                n.r[6] = ((n.r[6] as u32) >> 5) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32) >> 5) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BF494u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x80264CB4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf494(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF494 => {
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
                cur_pc = 0x802BF514;
            }
            0x802BF514 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xF8)) as i32 as i64 as u64;
                cur_pc = 0x802BF518;
            }
            0x802BF518 => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf534(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF534 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[17]);
                n.r[16] = n.r8((n.r[25] as u32).wrapping_add(0xEA)) as u64;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF644; return;
                } else {
                    cur_pc = 0x802BF560;
                }
            }
            0x802BF560 => {
                cyc += 7;
                n.r[16] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[17] = 0x0u64;
                n.r[12] = n.r8((n.r[25] as u32).wrapping_add(0xE9)) as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[16] as u32).wrapping_add(0xD)) as u64;
                cur_pc = 0x802BF578;
            }
            0x802BF578 => {
                cyc += 2;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF5B4; return;
                } else {
                    cur_pc = 0x802BF580;
                }
            }
            0x802BF580 => {
                cyc += 3;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = n.r[16] == n.r[17];
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BF5A8;
                } else {
                    cur_pc = 0x802BF58C;
                }
            }
            0x802BF58C => {
                cyc += 4;
                n.r[15] = n.r8(n.r[13] as u32) as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BF5A8;
                } else {
                    cur_pc = 0x802BF59C;
                }
            }
            0x802BF59C => {
                cyc += 3;
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF644; return;
                } else {
                    cur_pc = 0x802BF5A8;
                }
            }
            0x802BF5A8 => {
                cyc += 3;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BF578; return; }
                    cur_pc = 0x802BF578;
                } else {
                    n.cycles = cyc; n.pc = 0x802BF5B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf5b4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF5B4 => {
                cyc += 24;
                n.r[12] = 0x1u64;
                n.w8((n.r[25] as u32).wrapping_add(0xEA), n.r[12] as u8);
                n.r[12] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x4A40)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF803C0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDFD4)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x49F0)) as i32 as i64 as u64;
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[14] as u32);
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x4030)) as i32 as i64 as u64;
                n.r[14] = ((n.r[25] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = 0xFCu64;
                n.divu(n.r[14] as u32, n.r[13] as u32);
                n.r[14] = n.lo;
                n.r[14] = n.lo;
                n.r[12] = 0xFFFFFFFF803C0000u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x802BF618;
                } else {
                    cur_pc = 0x802BF614;
                }
            }
            0x802BF614 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BF614); return;
            }
            0x802BF618 => {
                cyc += 4;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFDFD8)) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                cur_pc = 0x802BF624;
            }
            0x802BF624 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF644; return;
                } else {
                    cur_pc = 0x802BF62C;
                }
            }
            0x802BF62C => {
                cyc += 3;
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x11)) as u64;
                let b_taken = n.r[13] != n.r[14];
                if b_taken {
                    n.r[12] = ((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BF624; return; }
                    cur_pc = 0x802BF624;
                } else {
                    cur_pc = 0x802BF638;
                }
            }
            0x802BF638 => {
                cyc += 3;
                n.w8((n.r[12] as u32).wrapping_add(0x12), 0u64 as u8);
                let b_taken = 0u64 == 0u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BF624; return; }
                    cur_pc = 0x802BF624;
                } else {
                    n.cycles = cyc; n.pc = 0x802BF644; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf644(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF644 => {
                cyc += 9;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x802BF668 => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF90)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[12]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[21]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[22]);
                n.w64((n.r[29] as u32).wrapping_add(0x68), n.r[23]);
                cur_pc = 0x802BF6A4;
            }
            0x802BF6A4 => {
                cyc += 9;
                n.r[12] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[23] = 0x0u64;
                n.r[13] = n.r32((n.r[12] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[12] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BF6C4;
            }
            0x802BF6C4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[14];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF850; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BF6CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf6cc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF6CC => {
                cyc += 8;
                n.r[16] = n.r8(n.r[13] as u32) as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[17] = ((n.r[16] as u32) << 1) as i32 as i64 as u64;
                n.r[20] = ((n.r[17] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[20] = n.r16(n.r[20] as u32) as u64;
                let b_taken = n.r[20] != 0u64;
                if b_taken {
                    cur_pc = 0x802BF704;
                } else {
                    cur_pc = 0x802BF6EC;
                }
            }
            0x802BF6EC => {
                cyc += 6;
                n.r[20] = ((n.r[16] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[20] = n.r8(n.r[20] as u32) as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[20] != n.r[1];
                if b_taken {
                    cur_pc = 0x802BF718;
                } else {
                    cur_pc = 0x802BF704;
                }
            }
            0x802BF704 => {
                cyc += 5;
                n.r[16] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[16] = ((n.r[16] as u32) << 1) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF6C4; return;
                } else {
                    cur_pc = 0x802BF718;
                }
            }
            0x802BF718 => {
                cyc += 4;
                n.r[16] = n.r8((n.r[13] as u32).wrapping_add(0x2)) as u64;
                n.r[17] = ((n.r[13] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.r[18] = 0x0u64;
                cur_pc = 0x802BF724;
            }
            0x802BF724 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF774; return;
                } else {
                    cur_pc = 0x802BF72C;
                }
            }
            0x802BF72C => {
                cyc += 7;
                n.r[19] = n.r8(n.r[17] as u32) as u64;
                n.r[1] = 0x64u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[22] = ((n.r[19] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[20] = n.r8(n.r[22] as u32) as u64;
                let b_taken = n.r[20] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF76C; return;
                } else {
                    cur_pc = 0x802BF748;
                }
            }
            0x802BF748 => {
                cyc += 7;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32) << 1) as i32 as i64 as u64;
                n.r[20] = ((n.r[19] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[20] = n.r16(n.r[20] as u32) as u64;
                let b_taken = n.r[20] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF76C; return;
                } else {
                    cur_pc = 0x802BF764;
                }
            }
            0x802BF764 => {
                cyc += 3;
                n.r[20] = n.r8((n.r[17] as u32).wrapping_add(0x1)) as u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(n.r[20] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BF76C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf76c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF76C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[17] = ((n.r[17] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF724; return;
                } else {
                    cur_pc = 0x802BF774;
                }
            }
            0x802BF774 => {
                cyc += 4;
                n.r[19] = n.r8((n.r[13] as u32).wrapping_add(0x1)) as u64;
                n.r[1] = if (n.r[18] as i64) < (n.r[19] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF848; return;
                } else {
                    cur_pc = 0x802BF784;
                }
            }
            0x802BF784 => {
                cyc += 3;
                n.r[23] = 0x1u64;
                n.r[31] = 0xFFFFFFFF802BF790u64;
                n.r[11] = n.r8(n.r[13] as u32) as u64;
                n.cycles = cyc; n.pc = 0x802BF1F0; return;
            }
            0x802BF790 => {
                cyc += 27;
                n.r[19] = n.r8(n.r[13] as u32) as u64;
                n.r[16] = 0x1u64;
                n.r[21] = 0xFFFFFFFF80360000u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[18] = ((n.r[19] as u32) << 1) as i32 as i64 as u64;
                n.r[20] = ((n.r[18] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[20] as u32).wrapping_add(0x48), n.r[16] as u16);
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x49E0)) as i32 as i64 as u64;
                n.r[21] = n.r16(n.r[21] as u32) as u64;
                n.r[20] = ((n.r[20] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[20] = ((n.r[18] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[16] = ((n.r[20] as u32).wrapping_add(0x88)) as i32 as i64 as u64;
                n.w16(n.r[16] as u32, n.r[21] as u16);
                n.r[21] = 0xFFFFFFFF80360000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x49E2)) as i32 as i64 as u64;
                n.r[21] = n.r16(n.r[21] as u32) as u64;
                n.r[16] = ((n.r[20] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w16(n.r[16] as u32, n.r[21] as u16);
                n.r[21] = 0xFFFFFFFF80360000u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(0x49E4)) as i32 as i64 as u64;
                n.r[21] = n.r16(n.r[21] as u32) as u64;
                n.r[16] = ((n.r[20] as u32).wrapping_add(0xC8)) as i32 as i64 as u64;
                n.w16(n.r[16] as u32, n.r[21] as u16);
                n.r[18] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[20] = n.r32((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x802BF7F8;
            }
            0x802BF7F8 => {
                cyc += 2;
                let b_taken = n.r[18] == n.r[20];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF848; return;
                } else {
                    cur_pc = 0x802BF800;
                }
            }
            0x802BF800 => {
                cyc += 3;
                n.r[16] = n.r16((n.r[18] as u32).wrapping_add(0x52)) as u64;
                let b_taken = n.r[16] != n.r[19];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF810; return;
                } else {
                    cur_pc = 0x802BF80C;
                }
            }
            0x802BF80C => {
                cyc += 2;
                n.w8((n.r[18] as u32).wrapping_add(0x51), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x802BF810; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf810(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF810 => {
                cyc += 3;
                n.r[21] = n.r8((n.r[18] as u32).wrapping_add(0x57)) as u64;
                let b_taken = n.r[21] != n.r[19];
                if b_taken {
                    cur_pc = 0x802BF840;
                } else {
                    cur_pc = 0x802BF81C;
                }
            }
            0x802BF81C => {
                cyc += 7;
                n.r[21] = ((n.r[25] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[21] = ((n.r[21] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[21] = n.r8(n.r[21] as u32) as u64;
                n.r[1] = 0x64u64;
                let b_taken = n.r[21] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BF840;
                } else {
                    cur_pc = 0x802BF838;
                }
            }
            0x802BF838 => {
                cyc += 3;
                n.r[21] = 0x1u64;
                n.w8((n.r[18] as u32).wrapping_add(0x51), n.r[21] as u8);
                cur_pc = 0x802BF840;
            }
            0x802BF840 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[18] = ((n.r[18] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF7F8; return;
                } else {
                    cur_pc = 0x802BF848;
                }
            }
            0x802BF848 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[13] = n.r[17];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF6C4; return;
                } else {
                    cur_pc = 0x802BF850;
                }
            }
            0x802BF850 => {
                cyc += 2;
                let b_taken = n.r[23] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF6A4; return;
                } else {
                    cur_pc = 0x802BF858;
                }
            }
            0x802BF858 => {
                cyc += 16;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[11] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[22] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                n.r[23] = n.r64((n.r[29] as u32).wrapping_add(0x68));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf898(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF898 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.r[2] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[3] = n.r8((n.r[2] as u32).wrapping_add(0x5)) as u64;
                let b_taken = n.r[3] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF954; return;
                } else {
                    cur_pc = 0x802BF8C0;
                }
            }
            0x802BF8C0 => {
                cyc += 5;
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BF8D0;
            }
            0x802BF8D0 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[4];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF95C; return;
                } else {
                    cur_pc = 0x802BF8D8;
                }
            }
            0x802BF8D8 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0x34)) as u64;
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF94C; return;
                } else {
                    cur_pc = 0x802BF8E4;
                }
            }
            0x802BF8E4 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0x32)) as u64;
                let b_taken = n.r[5] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF94C; return;
                } else {
                    cur_pc = 0x802BF8F0;
                }
            }
            0x802BF8F0 => {
                cyc += 4;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0x33)) as u64;
                n.r[1] = 0xFFu64;
                let b_taken = n.r[5] != n.r[1];
                if b_taken {
                    cur_pc = 0x802BF91C;
                } else {
                    cur_pc = 0x802BF900;
                }
            }
            0x802BF900 => {
                cyc += 5;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r16((n.r[5] as u32).wrapping_add(0x77FE)) as u64;
                n.r[1] = if (n.r[5] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF94C; return;
                } else {
                    cur_pc = 0x802BF914;
                }
            }
            0x802BF914 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF944; return;
                } else {
                    cur_pc = 0x802BF91C;
                }
            }
            0x802BF91C => {
                cyc += 3;
                n.r[1] = if (n.r[13] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF94C; return;
                } else {
                    cur_pc = 0x802BF928;
                }
            }
            0x802BF928 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BF930u64;
                n.cycles = cyc; n.pc = 0x802BFBF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf930(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF930 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BF938u64;
                n.cycles = cyc; n.pc = 0x802C04F0; return;
            }
            0x802BF938 => {
                cyc += 3;
                n.r[5] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[3] as u32).wrapping_add(0x34), n.r[5] as u8);
                if b_taken {
                    cur_pc = 0x802BF94C;
                } else {
                    cur_pc = 0x802BF944;
                }
            }
            0x802BF944 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BF94Cu64;
                n.cycles = cyc; n.pc = 0x802C04F0; return;
            }
            0x802BF94C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BF8D0; return;
                } else {
                    cur_pc = 0x802BF954;
                }
            }
            0x802BF954 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BF95Cu64;
                n.cycles = cyc; n.pc = 0x802BF978; return;
            }
            0x802BF95C => {
                cyc += 7;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bf978(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BF978 => {
                cyc += 29;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[13]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x60), n.r[21]);
                n.r[15] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[15] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[5] = 0x64u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[17] = n.r16((n.r[14] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.r[18] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[16] = ((n.r[16] as u32) << 16) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32) << 16) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BF9ECu64;
                n.r[18] = ((n.r[18] as u32) << 16) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BFB50; return;
            }
            0x802BF9EC => {
                cyc += 3;
                n.r[19] = 0xFFFFFFFF80300000u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x63E0)) as i32 as i64 as u64;
                cur_pc = 0x802BF9F4;
            }
            0x802BF9F4 => {
                cyc += 4;
                n.r[21] = n.r8(n.r[19] as u32) as u64;
                n.r[1] = if (n.r[21] as i64) < (n.r[20] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802BFA0C;
                } else {
                    cur_pc = 0x802BFA04;
                }
            }
            0x802BFA04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BF9F4; return; }
                    cur_pc = 0x802BF9F4;
                } else {
                    cur_pc = 0x802BFA0C;
                }
            }
            0x802BFA0C => {
                cyc += 3;
                n.r[14] = n.r8((n.r[19] as u32).wrapping_add(0x1)) as u64;
                n.r[15] = 0x0u64;
                cur_pc = 0x802BFA14;
            }
            0x802BFA14 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[14];
                n.r[1] = if (n.r[13] as i64) < (100i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BFB0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802BFA1C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bfa1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BFA1C => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802BFA30;
                } else {
                    cur_pc = 0x802BFA24;
                }
            }
            0x802BFA24 => {
                cyc += 3;
                n.r[19] = 0xFFFFFFFF80300000u64;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x6350)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BFA4C;
                } else {
                    cur_pc = 0x802BFA30;
                }
            }
            0x802BFA30 => {
                cyc += 7;
                n.r[4] = 0xFFFFFFFF803F0000u64;
                n.r[4] = n.r16((n.r[4] as u32).wrapping_add(0x77FE)) as u64;
                n.r[19] = 0xFFFFFFFF80300000u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x6344)) as i32 as i64 as u64;
                n.r[1] = if (n.r[4] as i64) < (20i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BFB14; return;
                } else {
                    cur_pc = 0x802BFA4C;
                }
            }
            0x802BFA4C => {
                cyc += 3;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF802BFA58u64;
                n.r[5] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802BFB50; return;
            }
            0x802BFA58 => {
                cyc += 4;
                n.r[21] = n.r16(n.r[19] as u32) as u64;
                n.r[1] = if (n.r[20] as i64) < (n.r[21] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x802BFA70;
                } else {
                    cur_pc = 0x802BFA68;
                }
            }
            0x802BFA68 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BFA58; return; }
                    cur_pc = 0x802BFA58;
                } else {
                    cur_pc = 0x802BFA70;
                }
            }
            0x802BFA70 => {
                cyc += 8;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3FF8)) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[16] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[17] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x8), n.r[18] as u32);
                n.r[4] = n.r32((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BFA90u64;
                n.r[5] = n.r32((n.r[19] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BFB50; return;
            }
            0x802BFA90 => {
                cyc += 7;
                n.r[4] = n.r8((n.r[2] as u32).wrapping_add(0x5)) as u64;
                n.r[5] = 0xFFFFFFFF803F0000u64;
                n.r[5] = n.r8((n.r[5] as u32).wrapping_sub(0x901)) as u64;
                n.multu(n.r[4] as u32, n.r[20] as u32);
                n.r[4] = n.lo;
                let b_taken = n.r[5] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BFAB0; return;
                } else {
                    cur_pc = 0x802BFAAC;
                }
            }
            0x802BFAAC => {
                cyc += 2;
                n.r[4] = ((n.r[4] as u32) << 1) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BFAB0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bfab0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BFAB0 => {
                cyc += 10;
                n.w32((n.r[3] as u32).wrapping_add(0xC), n.r[4] as u32);
                n.r[4] = 0xFFFFFFFFFC180000u64;
                n.w32((n.r[3] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x14), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x24), 0u32);
                let b_taken = n.r[15] == 0u64;
                n.w32((n.r[3] as u32).wrapping_add(0x28), n.r[4] as u32);
                if b_taken {
                    cur_pc = 0x802BFAE4;
                } else {
                    cur_pc = 0x802BFAD8;
                }
            }
            0x802BFAD8 => {
                cyc += 3;
                n.r[4] = 0xAu64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[3] as u32).wrapping_add(0x2C), n.r[4] as u16);
                if b_taken {
                    cur_pc = 0x802BFAE8;
                } else {
                    cur_pc = 0x802BFAE4;
                }
            }
            0x802BFAE4 => {
                cyc += 2;
                n.w16((n.r[3] as u32).wrapping_add(0x2C), 0u64 as u16);
                cur_pc = 0x802BFAE8;
            }
            0x802BFAE8 => {
                cyc += 7;
                n.w8((n.r[3] as u32).wrapping_add(0x2E), 0u64 as u8);
                n.w8((n.r[3] as u32).wrapping_add(0x30), 0u64 as u8);
                n.r[4] = n.r16((n.r[19] as u32).wrapping_add(0x2)) as u64;
                n.w8((n.r[3] as u32).wrapping_add(0x34), 0u64 as u8);
                n.w8((n.r[3] as u32).wrapping_add(0x35), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802BFB04u64;
                n.w8((n.r[3] as u32).wrapping_add(0x31), n.r[4] as u8);
                n.cycles = cyc; n.pc = 0x802C04F0; return;
            }
            0x802BFB04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BFA14; return;
                } else {
                    cur_pc = 0x802BFB0C;
                }
            }
            0x802BFB0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BFB14u64;
                n.cycles = cyc; n.pc = 0x802BFBF4; return;
            }
            0x802BFB14 => {
                cyc += 15;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[13] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x60));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bfb50(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BFB50 => {
                cyc += 20;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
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
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[25]);
                n.r[31] = 0xFFFFFFFF802BFBA0u64;
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[28]);
                n.cycles = cyc; n.pc = 0x8026A828; return;
            }
            0x802BFBA0 => {
                cyc += 21;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[20] = n.r[2];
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
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bfbf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BFBF4 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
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
                n.w64((n.r[29] as u32).wrapping_add(0x78), n.r[24]);
                n.w64((n.r[29] as u32).wrapping_add(0x80), n.r[25]);
                n.w64((n.r[29] as u32).wrapping_add(0x88), n.r[28]);
                n.r[4] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                n.r[5] = n.r8((n.r[4] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[5] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BFCCC; return;
                } else {
                    cur_pc = 0x802BFC54;
                }
            }
            0x802BFC54 => {
                cyc += 5;
                n.r[5] = 0xFFFFFFFF80300000u64;
                n.r[8] = n.r8((n.r[3] as u32).wrapping_add(0x31)) as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x633C)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x802BFC64;
            }
            0x802BFC64 => {
                cyc += 3;
                n.r[7] = n.r8(n.r[5] as u32) as i8 as i64 as u64;
                let b_taken = n.r[7] == n.r[6];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BFCCC; return;
                } else {
                    cur_pc = 0x802BFC70;
                }
            }
            0x802BFC70 => {
                cyc += 2;
                let b_taken = n.r[7] != n.r[8];
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BFC64; return; }
                    cur_pc = 0x802BFC64;
                } else {
                    cur_pc = 0x802BFC78;
                }
            }
            0x802BFC78 => {
                cyc += 8;
                n.r[5] = 0x4u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r64((n.r[4] as u32).wrapping_add(0x49D8));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) >> 8) as i32 as i64 as u64;
                n.divu(n.r[4] as u32, n.r[5] as u32);
                let b_taken = n.r[5] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BFC9C; return;
                } else {
                    cur_pc = 0x802BFC98;
                }
            }
            0x802BFC98 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x802BFC98); return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bfc9c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BFC9C => {
                cyc += 11;
                n.r[5] = n.r32((n.r[25] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[4] = n.lo;
                n.r[4] = n.hi;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[5] as u32);
                n.r[5] = n.r32(n.r[3] as u32) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[3] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[3] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) >> 11) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) >> 11) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BFCC8u64;
                n.r[7] = ((n.r[7] as u32) >> 11) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80288284; return;
            }
            0x802BFCC8 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                cur_pc = 0x802BFCCC;
            }
            0x802BFCCC => {
                cyc += 20;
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
                n.r[24] = n.r64((n.r[29] as u32).wrapping_add(0x78));
                n.r[25] = n.r64((n.r[29] as u32).wrapping_add(0x80));
                n.r[28] = n.r64((n.r[29] as u32).wrapping_add(0x88));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bfd1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BFD1C => {
                cyc += 12;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[7]);
                n.r[3] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[7] = ((n.r[7] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[3] as u32).wrapping_add(0x5)) as u64;
                let b_taken = n.r[4] != 0u64;
                if b_taken {
                    cur_pc = 0x802BFD84;
                } else {
                    cur_pc = 0x802BFD4C;
                }
            }
            0x802BFD4C => {
                cyc += 6;
                n.r[2] = n.r[3];
                n.r[3] = n.r32((n.r[2] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[2] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[2] as u32)) as i32 as i64 as u64;
                cur_pc = 0x802BFD60;
            }
            0x802BFD60 => {
                cyc += 2;
                let b_taken = n.r[3] == n.r[4];
                if b_taken {
                    cur_pc = 0x802BFD8C;
                } else {
                    cur_pc = 0x802BFD68;
                }
            }
            0x802BFD68 => {
                cyc += 3;
                n.r[5] = n.r8((n.r[3] as u32).wrapping_add(0x32)) as u64;
                let b_taken = n.r[5] != n.r[7];
                if b_taken {
                    cur_pc = 0x802BFD7C;
                } else {
                    cur_pc = 0x802BFD74;
                }
            }
            0x802BFD74 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BFD7Cu64;
                n.cycles = cyc; n.pc = 0x802C04F0; return;
            }
            0x802BFD7C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BFD60; return; }
                    cur_pc = 0x802BFD60;
                } else {
                    cur_pc = 0x802BFD84;
                }
            }
            0x802BFD84 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802BFD8Cu64;
                n.cycles = cyc; n.pc = 0x802BFDAC; return;
            }
            0x802BFD8C => {
                cyc += 8;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[7] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bfdac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BFDAC => {
                cyc += 25;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[14]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[15]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[16]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[17]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[18]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[19]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[20]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[21]);
                n.r[15] = n.r32(n.r[2] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[7] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[15] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[2] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[16] = ((n.r[16] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r16(n.r[14] as u32) as i16 as i64 as u64;
                n.r[18] = n.r16((n.r[14] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BFE10u64;
                n.r[5] = 0x64u64;
                n.cycles = cyc; n.pc = 0x802BFB50; return;
            }
            0x802BFE10 => {
                cyc += 3;
                n.r[19] = 0xFFFFFFFF80300000u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0x63D4)) as i32 as i64 as u64;
                cur_pc = 0x802BFE18;
            }
            0x802BFE18 => {
                cyc += 4;
                n.r[21] = n.r16(n.r[19] as u32) as u64;
                n.r[1] = if (n.r[20] as i64) < (n.r[21] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802BFE30; return;
                } else {
                    cur_pc = 0x802BFE28;
                }
            }
            0x802BFE28 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[19] = ((n.r[19] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802BFE18; return; }
                    cur_pc = 0x802BFE18;
                } else {
                    n.cycles = cyc; n.pc = 0x802BFE30; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bfe30(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BFE30 => {
                cyc += 11;
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x3FF8)) as i32 as i64 as u64;
                n.r[16] = ((n.r[16] as u32) << 16) as i32 as i64 as u64;
                n.r[17] = ((n.r[17] as u32) << 11) as i32 as i64 as u64;
                n.r[18] = ((n.r[18] as u32) << 16) as i32 as i64 as u64;
                n.w32(n.r[3] as u32, n.r[16] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x4), n.r[17] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x8), n.r[18] as u32);
                n.r[4] = n.r32((n.r[19] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802BFE5Cu64;
                n.r[5] = n.r32((n.r[19] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802BFB50; return;
            }
            0x802BFE5C => {
                cyc += 20;
                n.r[16] = n.r8((n.r[15] as u32).wrapping_add(0x5)) as u64;
                n.w32((n.r[3] as u32).wrapping_add(0x10), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x14), 0u32);
                n.multu(n.r[16] as u32, n.r[20] as u32);
                n.w32((n.r[3] as u32).wrapping_add(0x18), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x20), 0u32);
                n.w32((n.r[3] as u32).wrapping_add(0x24), 0u32);
                n.w16((n.r[3] as u32).wrapping_add(0x2C), 0u64 as u16);
                n.w8((n.r[3] as u32).wrapping_add(0x2E), 0u64 as u8);
                n.w8((n.r[3] as u32).wrapping_add(0x30), 0u64 as u8);
                n.r[16] = n.lo;
                n.w32((n.r[3] as u32).wrapping_add(0xC), n.r[16] as u32);
                n.r[16] = 0xFFFFFFFFFC180000u64;
                n.w32((n.r[3] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.r[16] = n.r16((n.r[19] as u32).wrapping_add(0x2)) as u64;
                n.w8((n.r[3] as u32).wrapping_add(0x34), 0u64 as u8);
                n.w8((n.r[3] as u32).wrapping_add(0x35), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF802BFEACu64;
                n.w8((n.r[3] as u32).wrapping_add(0x31), n.r[16] as u8);
                n.cycles = cyc; n.pc = 0x802C04F0; return;
            }
            0x802BFEAC => {
                cyc += 14;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[4] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                n.r[5] = n.r64((n.r[29] as u32).wrapping_add(0x18));
                n.r[14] = n.r64((n.r[29] as u32).wrapping_add(0x20));
                n.r[15] = n.r64((n.r[29] as u32).wrapping_add(0x28));
                n.r[16] = n.r64((n.r[29] as u32).wrapping_add(0x30));
                n.r[17] = n.r64((n.r[29] as u32).wrapping_add(0x38));
                n.r[18] = n.r64((n.r[29] as u32).wrapping_add(0x40));
                n.r[19] = n.r64((n.r[29] as u32).wrapping_add(0x48));
                n.r[20] = n.r64((n.r[29] as u32).wrapping_add(0x50));
                n.r[21] = n.r64((n.r[29] as u32).wrapping_add(0x58));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bfee4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BFEE4 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[2] = 0xFFFFFFFF803F0000u64;
                n.r[2] = n.r8((n.r[2] as u32).wrapping_add(0x7801)) as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.r[3] = 0xFFFFFFFF803F0000u64;
                n.r[1] = 0x1u64;
                n.w64(n.r[29] as u32, n.r[31]);
                let b_taken = n.r[2] == n.r[1];
                n.r[3] = ((n.r[3] as u32).wrapping_add(0x7800)) as i32 as i64 as u64;
                if b_taken {
                    cur_pc = 0x802BFF48;
                } else {
                    cur_pc = 0x802BFF0C;
                }
            }
            0x802BFF0C => {
                cyc += 3;
                n.r[1] = 0x2u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BFF50;
                } else {
                    cur_pc = 0x802BFF18;
                }
            }
            0x802BFF18 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x96)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BFF50;
                } else {
                    cur_pc = 0x802BFF28;
                }
            }
            0x802BFF28 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x97)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BFF50;
                } else {
                    cur_pc = 0x802BFF38;
                }
            }
            0x802BFF38 => {
                cyc += 4;
                n.r[2] = n.r8((n.r[28] as u32).wrapping_add(0x98)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[2] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BFF50;
                } else {
                    cur_pc = 0x802BFF48;
                }
            }
            0x802BFF48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[3] as u32, 0u64 as u8);
                if b_taken {
                    cur_pc = 0x802BFF58;
                } else {
                    cur_pc = 0x802BFF50;
                }
            }
            0x802BFF50 => {
                cyc += 3;
                n.r[2] = 0x1u64;
                n.w8(n.r[3] as u32, n.r[2] as u8);
                cur_pc = 0x802BFF58;
            }
            0x802BFF58 => {
                cyc += 5;
                n.r[31] = n.r64(n.r[29] as u32);
                n.r[2] = n.r64((n.r[29] as u32).wrapping_add(0x8));
                n.r[3] = n.r64((n.r[29] as u32).wrapping_add(0x10));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802bff6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802BFF6C => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w64((n.r[29] as u32).wrapping_add(0x8), n.r[2]);
                n.r[1] = 0xFFu64;
                n.w64(n.r[29] as u32, n.r[31]);
                n.w64((n.r[29] as u32).wrapping_add(0x10), n.r[3]);
                n.w64((n.r[29] as u32).wrapping_add(0x18), n.r[4]);
                n.w64((n.r[29] as u32).wrapping_add(0x20), n.r[5]);
                n.w64((n.r[29] as u32).wrapping_add(0x28), n.r[6]);
                n.w64((n.r[29] as u32).wrapping_add(0x30), n.r[7]);
                n.w64((n.r[29] as u32).wrapping_add(0x38), n.r[8]);
                n.w64((n.r[29] as u32).wrapping_add(0x40), n.r[9]);
                n.w64((n.r[29] as u32).wrapping_add(0x48), n.r[10]);
                n.w64((n.r[29] as u32).wrapping_add(0x50), n.r[11]);
                n.w64((n.r[29] as u32).wrapping_add(0x58), n.r[12]);
                let b_taken = n.r[24] == n.r[1];
                n.r[2] = n.r[11];
                if b_taken {
                    cur_pc = 0x802BFFC4;
                } else {
                    cur_pc = 0x802BFFAC;
                }
            }
            0x802BFFAC => {
                cyc += 6;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D1), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x34D2), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x802BFFE0;
                } else {
                    cur_pc = 0x802BFFC4;
                }
            }
            0x802BFFC4 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[28] == n.r[1];
                if b_taken {
                    cur_pc = 0x802BFFD8;
                } else {
                    cur_pc = 0x802BFFD0;
                }
            }
            0x802BFFD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = 0x0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C024C; return;
                } else {
                    cur_pc = 0x802BFFD8;
                }
            }
            0x802BFFD8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[15] = 0x64u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C024C; return;
                } else {
                    cur_pc = 0x802BFFE0;
                }
            }
            0x802BFFE0 => {
                cyc += 4;
                n.r[10] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0xD)) as u64;
                let b_taken = n.r[10] != n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802C000C; return;
                } else {
                    cur_pc = 0x802BFFF0;
                }
            }
            0x802BFFF0 => {
                cyc += 5;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x7807), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.cycles = cyc; n.pc = 0x802C0000; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

