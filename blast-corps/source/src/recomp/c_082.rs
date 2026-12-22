// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8028B030 {
            if v_pc < 0x8028A828 {
                if v_pc < 0x8028A458 {
                    if v_pc < 0x8028A1EC {
                        if v_pc >= 0x8028A004 && v_pc <= 0x8028A0A0 { f_8028a004(n); }
                        else                         if v_pc >= 0x8028A0A8 && v_pc <= 0x8028A128 { f_8028a0a8(n); }
                        else                         if v_pc >= 0x8028A150 && v_pc <= 0x8028A1D8 { f_8028a150(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028A1EC && v_pc <= 0x8028A260 { f_8028a1ec(n); }
                        else                         if v_pc >= 0x8028A27C && v_pc <= 0x8028A2E8 { f_8028a27c(n); }
                        else                         if v_pc >= 0x8028A308 && v_pc <= 0x8028A3BC { f_8028a308(n); }
                        else                         if v_pc >= 0x8028A3C4 && v_pc <= 0x8028A444 { f_8028a3c4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028A618 {
                        if v_pc >= 0x8028A458 && v_pc <= 0x8028A4E4 { f_8028a458(n); }
                        else                         if v_pc >= 0x8028A4F0 && v_pc <= 0x8028A578 { f_8028a4f0(n); }
                        else                         if v_pc >= 0x8028A580 && v_pc <= 0x8028A5B4 { f_8028a580(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028A618 && v_pc <= 0x8028A6A8 { f_8028a618(n); }
                        else                         if v_pc >= 0x8028A6B8 && v_pc <= 0x8028A71C { f_8028a6b8(n); }
                        else                         if v_pc >= 0x8028A724 && v_pc <= 0x8028A76C { f_8028a724(n); }
                        else                         if v_pc >= 0x8028A780 && v_pc <= 0x8028A7E0 { f_8028a780(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8028AC3C {
                    if v_pc < 0x8028A9E0 {
                        if v_pc >= 0x8028A828 && v_pc <= 0x8028A8C4 { f_8028a828(n); }
                        else                         if v_pc >= 0x8028A8C8 && v_pc <= 0x8028A95C { f_8028a8c8(n); }
                        else                         if v_pc >= 0x8028A960 && v_pc <= 0x8028A9D0 { f_8028a960(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028A9E0 && v_pc <= 0x8028AA4C { f_8028a9e0(n); }
                        else                         if v_pc >= 0x8028AA74 && v_pc <= 0x8028AB08 { f_8028aa74(n); }
                        else                         if v_pc >= 0x8028AB1C && v_pc <= 0x8028ABA0 { f_8028ab1c(n); }
                        else                         if v_pc >= 0x8028ABB0 && v_pc <= 0x8028AC34 { f_8028abb0(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028ADF0 {
                        if v_pc >= 0x8028AC3C && v_pc <= 0x8028ACC0 { f_8028ac3c(n); }
                        else                         if v_pc >= 0x8028ACD4 && v_pc <= 0x8028AD58 { f_8028acd4(n); }
                        else                         if v_pc >= 0x8028AD68 && v_pc <= 0x8028AD98 { f_8028ad68(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028ADF0 && v_pc <= 0x8028AE78 { f_8028adf0(n); }
                        else                         if v_pc >= 0x8028AE88 && v_pc <= 0x8028AE88 { f_8028ae88(n); }
                        else                         if v_pc >= 0x8028AF08 && v_pc <= 0x8028AFA4 { f_8028af08(n); }
                        else                         if v_pc >= 0x8028AFB4 && v_pc <= 0x8028B018 { f_8028afb4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8028B794 {
                if v_pc < 0x8028B3AC {
                    if v_pc < 0x8028B1B0 {
                        if v_pc >= 0x8028B030 && v_pc <= 0x8028B0A8 { f_8028b030(n); }
                        else                         if v_pc >= 0x8028B0B0 && v_pc <= 0x8028B12C { f_8028b0b0(n); }
                        else                         if v_pc >= 0x8028B134 && v_pc <= 0x8028B1A0 { f_8028b134(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028B1B0 && v_pc <= 0x8028B218 { f_8028b1b0(n); }
                        else                         if v_pc >= 0x8028B220 && v_pc <= 0x8028B2B0 { f_8028b220(n); }
                        else                         if v_pc >= 0x8028B2BC && v_pc <= 0x8028B2F0 { f_8028b2bc(n); }
                        else                         if v_pc >= 0x8028B310 && v_pc <= 0x8028B398 { f_8028b310(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028B58C {
                        if v_pc >= 0x8028B3AC && v_pc <= 0x8028B434 { f_8028b3ac(n); }
                        else                         if v_pc >= 0x8028B448 && v_pc <= 0x8028B4F0 { f_8028b448(n); }
                        else                         if v_pc >= 0x8028B4FC && v_pc <= 0x8028B578 { f_8028b4fc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028B58C && v_pc <= 0x8028B638 { f_8028b58c(n); }
                        else                         if v_pc >= 0x8028B640 && v_pc <= 0x8028B6C0 { f_8028b640(n); }
                        else                         if v_pc >= 0x8028B6D8 && v_pc <= 0x8028B720 { f_8028b6d8(n); }
                        else                         if v_pc >= 0x8028B734 && v_pc <= 0x8028B734 { f_8028b734(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8028BB74 {
                    if v_pc < 0x8028B948 {
                        if v_pc >= 0x8028B794 && v_pc <= 0x8028B794 { f_8028b794(n); }
                        else                         if v_pc >= 0x8028B814 && v_pc <= 0x8028B8B4 { f_8028b814(n); }
                        else                         if v_pc >= 0x8028B8C4 && v_pc <= 0x8028B944 { f_8028b8c4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028B948 && v_pc <= 0x8028B9E0 { f_8028b948(n); }
                        else                         if v_pc >= 0x8028B9EC && v_pc <= 0x8028BA50 { f_8028b9ec(n); }
                        else                         if v_pc >= 0x8028BA5C && v_pc <= 0x8028BAE8 { f_8028ba5c(n); }
                        else                         if v_pc >= 0x8028BB00 && v_pc <= 0x8028BB6C { f_8028bb00(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8028BDE0 {
                        if v_pc >= 0x8028BB74 && v_pc <= 0x8028BBEC { f_8028bb74(n); }
                        else                         if v_pc >= 0x8028BBF4 && v_pc <= 0x8028BC8C { f_8028bbf4(n); }
                        else                         if v_pc >= 0x8028BCA8 && v_pc <= 0x8028BD30 { f_8028bca8(n); }
                        else                         if v_pc >= 0x8028BD44 && v_pc <= 0x8028BDD4 { f_8028bd44(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8028BDE0 && v_pc <= 0x8028BE70 { f_8028bde0(n); }
                        else                         if v_pc >= 0x8028BE8C && v_pc <= 0x8028BEFC { f_8028be8c(n); }
                        else                         if v_pc >= 0x8028BF04 && v_pc <= 0x8028BF34 { f_8028bf04(n); }
                        else                         if v_pc >= 0x8028BF68 && v_pc <= 0x8028BFD8 { f_8028bf68(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8028A004 || nxt > 0x8028BFD8 { return; }
    }
}

pub fn f_8028a004(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A004 => {
                cyc += 13;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFC120000u64;
                n.r[25] = n.r[25] | 0x1824u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFFF330000u64;
                n.r[9] = n.r[9] | 0xFFFFu64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                if b_taken {
                    cur_pc = 0x8028A064;
                } else {
                    cur_pc = 0x8028A038;
                }
            }
            0x8028A038 => {
                cyc += 12;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFFC120000u64;
                n.r[13] = n.r[13] | 0x7E24u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFFFFFF9FCu64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                cur_pc = 0x8028A064;
            }
            0x8028A064 => {
                cyc += 15;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBB000000u64;
                n.r[9] = n.r[9] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[4] as u32, n.r[13] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028A0A0 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0xBB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028A0A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a0a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A0A8 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0x27), 0u64 as u8);
                let b_taken = (n.r[14] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0x20), 0u32);
                if b_taken {
                    cur_pc = 0x8028A11C;
                } else {
                    cur_pc = 0x8028A0C0;
                }
            }
            0x8028A0C0 => {
                cyc += 8;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 1) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0xB98)) as i16 as i64 as u64;
                let b_taken = n.r[25] != n.r[8];
                if b_taken {
                    cur_pc = 0x8028A0EC;
                } else {
                    cur_pc = 0x8028A0E0;
                }
            }
            0x8028A0E0 => {
                cyc += 3;
                n.r[9] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x27), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x8028A0F8;
                } else {
                    cur_pc = 0x8028A0EC;
                }
            }
            0x8028A0EC => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[11] as u32);
                cur_pc = 0x8028A0F8;
            }
            0x8028A0F8 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    cur_pc = 0x8028A11C;
                } else {
                    cur_pc = 0x8028A104;
                }
            }
            0x8028A104 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0xBB0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8028A0C0; return; }
                    cur_pc = 0x8028A0C0;
                } else {
                    cur_pc = 0x8028A11C;
                }
            }
            0x8028A11C => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x27)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A158; return;
                } else {
                    cur_pc = 0x8028A128;
                }
            }
            0x8028A128 => {
                cyc += 10;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0xBB4)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0xB90)) as i32 as i64 as u64;
                n.multu(n.r[24] as u32, n.r[25] as u32);
                n.r[8] = n.lo;
                n.r[4] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028A150u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a150(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A150 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8028A1C0;
                } else {
                    cur_pc = 0x8028A158;
                }
            }
            0x8028A158 => {
                cyc += 24;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0xBB4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0xBB0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0xB90)) as i32 as i64 as u64;
                n.multu(n.r[10] as u32, n.r[11] as u32);
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0xBB0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = ((n.r[10] as u32) << 1) as i32 as i64 as u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0xB98), n.r[15] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[12] = n.lo;
                n.r[14] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[14] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0xBB0), n.r[8] as u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028A1B8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802A1040; return;
            }
            0x8028A1B8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028A1C0u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4E20; return;
            }
            0x8028A1C0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028A1D0 => {
                cyc += 3;
                n.r[1] = 0x9u64;
                n.div(n.r[5] as i32, n.r[1] as i32);
                cur_pc = 0x8028A1D8;
            }
            0x8028A1D8 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.r[15] = n.lo;
                n.r[14] = 0x1u64;
                let b_taken = (n.r[15] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A214; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A1EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a1ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A1EC => {
                cyc += 10;
                n.r[1] = 0x9u64;
                n.div(n.r[5] as i32, n.r[1] as i32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = n.lo;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8028A1EC; return; }
                    cur_pc = 0x8028A1EC;
                } else {
                    cur_pc = 0x8028A214;
                }
            }
            0x8028A214 => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                let b_taken = (n.r[10] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A360; return;
                } else {
                    cur_pc = 0x8028A220;
                }
            }
            0x8028A220 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A344; return;
                } else {
                    cur_pc = 0x8028A230;
                }
            }
            0x8028A230 => {
                cyc += 12;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[14] as u32) as u64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                n.w8((n.r[29] as u32).wrapping_add(0x4), n.r[15] as u8);
                n.r[25] = n.r32((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A308; return;
                } else {
                    cur_pc = 0x8028A260;
                }
            }
            0x8028A260 => {
                cyc += 7;
                n.r[9] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[11] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A308; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A27C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a27c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A27C => {
                cyc += 27;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[8] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as u64;
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.w8(n.r[11] as u32, n.r[9] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[25] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A308; return;
                } else {
                    cur_pc = 0x8028A2E8;
                }
            }
            0x8028A2E8 => {
                cyc += 8;
                n.r[12] = ((n.r[13] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8028A27C; return; }
                    cur_pc = 0x8028A27C;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A308; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a308(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A308 => {
                cyc += 15;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x4)) as u64;
                n.r[25] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w8(n.r[13] as u32, n.r[9] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[5] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A230; return;
                } else {
                    cur_pc = 0x8028A344;
                }
            }
            0x8028A344 => {
                cyc += 7;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[1] = 0x3u64;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[25] = n.lo;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[25] as u32);
                let b_taken = (n.r[25] as i64) > 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A220; return;
                } else {
                    cur_pc = 0x8028A360;
                }
            }
            0x8028A360 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028A370 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xBF0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028A390u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D64E0; return;
            }
            0x8028A390 => {
                cyc += 5;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[4] = 0x5u64;
                n.r[31] = 0xFFFFFFFF8028A3A4u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x802DA9E0; return;
            }
            0x8028A3A4 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xBC8)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028A3BCu64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x1B)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB0A0; return;
            }
            0x8028A3BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028A3C4u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802DB460; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a3c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A3C4 => {
                cyc += 8;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC10), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[2] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC35), 0u64 as u8);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028A3E4 => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF803A0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x3B50)) as u64;
                cur_pc = 0x8028A3EC;
            }
            0x8028A3EC => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x8028A41C;
                } else {
                    cur_pc = 0x8028A3FC;
                }
            }
            0x8028A3FC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028A404u64;
                n.cycles = cyc; n.pc = 0x8028A42C; return;
            }
            0x8028A404 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF8028A410u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB4D0; return;
            }
            0x8028A410 => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC10), n.r[15] as u8);
                cur_pc = 0x8028A41C;
            }
            0x8028A41C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028A42C => {
                cyc += 3;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xC10)) as u64;
                cur_pc = 0x8028A434;
            }
            0x8028A434 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A460; return;
                } else {
                    cur_pc = 0x8028A444;
                }
            }
            0x8028A444 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8028A458u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a458(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A458 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC10), 0u64 as u8);
                cur_pc = 0x8028A460;
            }
            0x8028A460 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028A470 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7F9C)) as i32 as i64 as u64;
                cur_pc = 0x8028A478;
            }
            0x8028A478 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xBD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[16] as u32);
                let b_taken = n.r[15] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AAF0; return;
                } else {
                    cur_pc = 0x8028A498;
                }
            }
            0x8028A498 => {
                cyc += 4;
                n.r[24] = 0xFFFFFFFF803A0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x3B50)) as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A514; return;
                } else {
                    cur_pc = 0x8028A4A8;
                }
            }
            0x8028A4A8 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0xC10)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A514; return;
                } else {
                    cur_pc = 0x8028A4B8;
                }
            }
            0x8028A4B8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBF8)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8028A4CCu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x8028A4CC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028A4D4u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB594; return;
            }
            0x8028A4D4 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[8] as u32).wrapping_add(0x4)) as u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A50C; return;
                } else {
                    cur_pc = 0x8028A4E4;
                }
            }
            0x8028A4E4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8028A4F0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCBD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a4f0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A4F0 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w16(n.r[10] as u32, 0u64 as u16);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[16] = n.r8((n.r[11] as u32).wrapping_add(0x1)) as i8 as i64 as u64;
                n.w8((n.r[11] as u32).wrapping_add(0x3), n.r[16] as u8);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8((n.r[12] as u32).wrapping_add(0x2), n.r[16] as u8);
                cur_pc = 0x8028A50C;
            }
            0x8028A50C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC10), 0u64 as u8);
                cur_pc = 0x8028A514;
            }
            0x8028A514 => {
                cyc += 11;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC28)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0xC38)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC2A), n.r[13] as u16);
                n.r[15] = n.r16(n.r[14] as u32) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = n.r[24] == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC28), n.r[15] as u16);
                if b_taken {
                    cur_pc = 0x8028A564;
                } else {
                    cur_pc = 0x8028A540;
                }
            }
            0x8028A540 => {
                cyc += 4;
                n.r[25] = n.r16(n.r[14] as u32) as u64;
                n.r[8] = n.r[25] & 0x4000u64;
                let b_taken = n.r[8] == 0u64;
                n.r[1] = 0xFFFFFFFFFFFFBFFFu64;
                if b_taken {
                    cur_pc = 0x8028A55C;
                } else {
                    cur_pc = 0x8028A550;
                }
            }
            0x8028A550 => {
                cyc += 3;
                n.r[9] = n.r[25] & n.r[1];
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[14] as u32, n.r[9] as u16);
                if b_taken {
                    cur_pc = 0x8028A564;
                } else {
                    cur_pc = 0x8028A55C;
                }
            }
            0x8028A55C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xC38), 0u32);
                cur_pc = 0x8028A564;
            }
            0x8028A564 => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7FA0)) as i32 as i64 as u64;
                n.r[1] = if n.r[10] < 0x6u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.r[1] = 0x5u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A5B4; return;
                } else {
                    cur_pc = 0x8028A578;
                }
            }
            0x8028A578 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A598; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A580; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a580(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A580 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xC2A)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r[11] | 0xD000u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC2A), n.r[12] as u16);
                if b_taken {
                    cur_pc = 0x8028A5B4;
                } else {
                    cur_pc = 0x8028A598;
                }
            }
            0x8028A598 => {
                cyc += 8;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC28)) as u64;
                n.r[1] = 0xFFFFFFFFFFFF0000u64;
                n.r[1] = n.r[1] | 0x2FFFu64;
                n.r[15] = n.r[13] & n.r[1];
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC28), n.r[15] as u16);
                cur_pc = 0x8028A5B4;
            }
            0x8028A5B4 => {
                cyc += 26;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0xC11)) as i8 as i64 as u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC12)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC13), n.r[24] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC14), n.r[8] as u8);
                n.r[9] = n.r8((n.r[25] as u32).wrapping_add(0x2)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC11), n.r[9] as u8);
                n.r[14] = n.r8((n.r[25] as u32).wrapping_add(0x3)) as i8 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0xC1E)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC12), n.r[14] as u8);
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0xC1F)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC24), n.r[10] as u8);
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0xC20)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.cycles = cyc; n.pc = 0x8028A618; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a618(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A618 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC25), n.r[11] as u8);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0xC21)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                cur_pc = 0x8028A634;
            }
            0x8028A634 => {
                cyc += 9;
                n.w8((n.r[1] as u32).wrapping_add(0xC26), n.r[12] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC27), n.r[13] as u8);
                let b_taken = n.r[8] != 0u64;
                n.r[1] = if n.r[9] < 0x101u64 { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8028A660;
                } else {
                    cur_pc = 0x8028A658;
                }
            }
            0x8028A658 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A6FC; return;
                } else {
                    cur_pc = 0x8028A660;
                }
            }
            0x8028A660 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x200u64;
                if b_taken {
                    cur_pc = 0x8028A678;
                } else {
                    cur_pc = 0x8028A670;
                }
            }
            0x8028A670 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A880; return;
                } else {
                    cur_pc = 0x8028A678;
                }
            }
            0x8028A678 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    cur_pc = 0x8028A690;
                } else {
                    cur_pc = 0x8028A688;
                }
            }
            0x8028A688 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A76C; return;
                } else {
                    cur_pc = 0x8028A690;
                }
            }
            0x8028A690 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    cur_pc = 0x8028A6A8;
                } else {
                    cur_pc = 0x8028A6A0;
                }
            }
            0x8028A6A0 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A880; return;
                } else {
                    cur_pc = 0x8028A6A8;
                }
            }
            0x8028A6A8 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A6C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A6B8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a6b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A6B8 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A880; return;
                } else {
                    cur_pc = 0x8028A6C0;
                }
            }
            0x8028A6C0 => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x4000000u64;
                if b_taken {
                    cur_pc = 0x8028A6D8;
                } else {
                    cur_pc = 0x8028A6D0;
                }
            }
            0x8028A6D0 => {
                cyc += 2;
                let b_taken = n.r[9] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A880; return;
                } else {
                    cur_pc = 0x8028A6D8;
                }
            }
            0x8028A6D8 => {
                cyc += 5;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[1] = 0x1000u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8028A6F4;
                } else {
                    cur_pc = 0x8028A6EC;
                }
            }
            0x8028A6EC => {
                cyc += 2;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A76C; return;
                } else {
                    cur_pc = 0x8028A6F4;
                }
            }
            0x8028A6F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A898; return;
                } else {
                    cur_pc = 0x8028A6FC;
                }
            }
            0x8028A6FC => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8028A714;
                } else {
                    cur_pc = 0x8028A70C;
                }
            }
            0x8028A70C => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A880; return;
                } else {
                    cur_pc = 0x8028A714;
                }
            }
            0x8028A714 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A724; return;
                } else {
                    cur_pc = 0x8028A71C;
                }
            }
            0x8028A71C => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A76C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A724; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a724(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A724 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x8028A734;
                } else {
                    cur_pc = 0x8028A72C;
                }
            }
            0x8028A72C => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A828; return;
                } else {
                    cur_pc = 0x8028A734;
                }
            }
            0x8028A734 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x8u64;
                if b_taken {
                    cur_pc = 0x8028A744;
                } else {
                    cur_pc = 0x8028A73C;
                }
            }
            0x8028A73C => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A880; return;
                } else {
                    cur_pc = 0x8028A744;
                }
            }
            0x8028A744 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    cur_pc = 0x8028A754;
                } else {
                    cur_pc = 0x8028A74C;
                }
            }
            0x8028A74C => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    cur_pc = 0x8028A76C;
                } else {
                    cur_pc = 0x8028A754;
                }
            }
            0x8028A754 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x8028A764;
                } else {
                    cur_pc = 0x8028A75C;
                }
            }
            0x8028A75C => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A828; return;
                } else {
                    cur_pc = 0x8028A764;
                }
            }
            0x8028A764 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A898; return;
                } else {
                    cur_pc = 0x8028A76C;
                }
            }
            0x8028A76C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x26u64;
                let b_taken = n.r[12] == n.r[1];
                n.r[1] = 0x31u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A7E0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A780; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a780(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A780 => {
                cyc += 2;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x8028A7E0;
                } else {
                    cur_pc = 0x8028A788;
                }
            }
            0x8028A788 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028A790u64;
                n.cycles = cyc; n.pc = 0x8025BEF8; return;
            }
            0x8028A790 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC30)) as u64;
                n.r[24] = n.r[13] & 0x40u64;
                let b_taken = n.r[24] == 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8028A7AC;
                } else {
                    cur_pc = 0x8028A7A4;
                }
            }
            0x8028A7A4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0xC40), 0u32);
                if b_taken {
                    cur_pc = 0x8028A7CC;
                } else {
                    cur_pc = 0x8028A7AC;
                }
            }
            0x8028A7AC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r16((n.r[25] as u32).wrapping_add(0xC30)) as u64;
                n.r[8] = n.r[25] & 0x80u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8028A7CC;
                } else {
                    cur_pc = 0x8028A7C0;
                }
            }
            0x8028A7C0 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xC40), n.r[9] as u32);
                cur_pc = 0x8028A7CC;
            }
            0x8028A7CC => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0xC30)) as u64;
                n.r[15] = n.r[14] & 0xC0u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8028A788; return; }
                    cur_pc = 0x8028A788;
                } else {
                    cur_pc = 0x8028A7E0;
                }
            }
            0x8028A7E0 => {
                cyc += 18;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_add(0xC30)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w16(n.r[11] as u32, n.r[10] as u16);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0xC32)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF7u64;
                n.w8((n.r[13] as u32).wrapping_add(0x2), n.r[12] as u8);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0xC33)) as i8 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x3), n.r[24] as u8);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[9] = n.r16(n.r[8] as u32) as u64;
                n.r[14] = n.r[9] & n.r[1];
                let b_taken = 0u64 == 0u64;
                n.w16(n.r[8] as u32, n.r[14] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A898; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A828; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a828(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A828 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8028A858;
                } else {
                    cur_pc = 0x8028A838;
                }
            }
            0x8028A838 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x2000u64;
                if b_taken {
                    cur_pc = 0x8028A898;
                } else {
                    cur_pc = 0x8028A850;
                }
            }
            0x8028A850 => {
                cyc += 2;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x8028A898;
                } else {
                    cur_pc = 0x8028A858;
                }
            }
            0x8028A858 => {
                cyc += 8;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFEFFFu64;
                n.r[4] = n.r16(n.r[12] as u32) as u64;
                n.r[5] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as i8 as i64 as u64;
                n.r[6] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as i8 as i64 as u64;
                n.r[13] = n.r[4] & n.r[1];
                n.r[31] = 0xFFFFFFFF8028A878u64;
                n.r[4] = n.r[13];
                n.cycles = cyc; n.pc = 0x8025BBE8; return;
            }
            0x8028A878 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8028A898;
                } else {
                    cur_pc = 0x8028A880;
                }
            }
            0x8028A880 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w16(n.r[24] as u32, 0u64 as u16);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8((n.r[25] as u32).wrapping_add(0x2), 0u64 as u8);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8((n.r[9] as u32).wrapping_add(0x3), 0u64 as u8);
                cur_pc = 0x8028A898;
            }
            0x8028A898 => {
                cyc += 11;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC34), 0u64 as u8);
                n.r[1] = 0x20000000u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[1] = n.r[1] | 0x1000u64;
                n.r[8] = n.r[14] & n.r[1];
                let b_taken = n.r[8] != 0u64;
                n.r[9] = n.r[15] & 0x2546u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A8C8; return;
                } else {
                    cur_pc = 0x8028A8C4;
                }
            }
            0x8028A8C4 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AB08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A8CC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a8c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A8C8 => {
                cyc += 2;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                cur_pc = 0x8028A8CC;
            }
            0x8028A8CC => {
                cyc += 6;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF6), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[10] = 0u64;
                n.w16((n.r[1] as u32).wrapping_add(0x7C34), 0u64 as u16);
                let b_taken = n.r[10] != 0u64;
                n.r[11] = n.r[15] & 0x440u64;
                if b_taken {
                    cur_pc = 0x8028A8EC;
                } else {
                    cur_pc = 0x8028A8E4;
                }
            }
            0x8028A8E4 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8028A8FC;
                } else {
                    cur_pc = 0x8028A8EC;
                }
            }
            0x8028A8EC => {
                cyc += 4;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0xC40)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x8028A940;
                } else {
                    cur_pc = 0x8028A8FC;
                }
            }
            0x8028A8FC => {
                cyc += 13;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[24] = ((n.r[12] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4456)) as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4BE0)) as i32 as i64 as u64;
                n.r[9] = 0x1u64;
                n.r[14] = ((n.r[9] as u32) << (n.r[8] as u32 & 31)) as i32 as i64 as u64;
                n.r[15] = n.r[25] & n.r[14];
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8028A93C;
                } else {
                    cur_pc = 0x8028A930;
                }
            }
            0x8028A930 => {
                cyc += 3;
                n.r[10] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x8028A940;
                } else {
                    cur_pc = 0x8028A93C;
                }
            }
            0x8028A93C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                cur_pc = 0x8028A940;
            }
            0x8028A940 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    cur_pc = 0x8028A95C;
                } else {
                    cur_pc = 0x8028A958;
                }
            }
            0x8028A958 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028A970; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A960; return;
                }
            }
            0x8028A95C => {
                cyc += 2;
                n.r[1] = 0x1000u64;
                n.cycles = cyc; n.pc = 0x8028A960; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a960(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A960 => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x8028A974;
                } else {
                    cur_pc = 0x8028A968;
                }
            }
            0x8028A968 => {
                cyc += 2;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8028A974;
                } else {
                    cur_pc = 0x8028A970;
                }
            }
            0x8028A970 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), 0u32);
                cur_pc = 0x8028A974;
            }
            0x8028A974 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7430)) as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = n.r[24] == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC35), n.r[11] as u8);
                if b_taken {
                    cur_pc = 0x8028A9B4;
                } else {
                    cur_pc = 0x8028A98C;
                }
            }
            0x8028A98C => {
                cyc += 8;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[4] = 0x1u64;
                n.r[5] = 0u64;
                n.r[8] = ((n.r[9] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[8] as u32);
                n.r[6] = n.r[9];
                n.r[31] = 0xFFFFFFFF8028A9ACu64;
                n.r[7] = ((n.r[9] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028ADF0; return;
            }
            0x8028A9AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AB08; return;
                } else {
                    cur_pc = 0x8028A9B4;
                }
            }
            0x8028A9B4 => {
                cyc += 3;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                let b_taken = n.r[17] == 0u64;
                n.r[1] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8028A9D0;
                } else {
                    cur_pc = 0x8028A9C0;
                }
            }
            0x8028A9C0 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AA7C; return;
                } else {
                    cur_pc = 0x8028A9C8;
                }
            }
            0x8028A9C8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AB08; return;
                } else {
                    cur_pc = 0x8028A9D0;
                }
            }
            0x8028A9D0 => {
                cyc += 4;
                n.r[17] = 0xFFFFFFFF80360000u64;
                n.r[17] = n.r8((n.r[17] as u32).wrapping_add(0x4456)) as u64;
                let b_taken = n.r[17] == 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AA1C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028A9E0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028a9e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028A9E0 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                n.r[1] = 0x9u64;
                if b_taken {
                    cur_pc = 0x8028AA1C;
                } else {
                    cur_pc = 0x8028A9E8;
                }
            }
            0x8028A9E8 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                n.r[1] = 0x10u64;
                if b_taken {
                    cur_pc = 0x8028AA00;
                } else {
                    cur_pc = 0x8028A9F0;
                }
            }
            0x8028A9F0 => {
                cyc += 2;
                let b_taken = n.r[17] == n.r[1];
                if b_taken {
                    cur_pc = 0x8028AA1C;
                } else {
                    cur_pc = 0x8028A9F8;
                }
            }
            0x8028A9F8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8028AA4C;
                } else {
                    cur_pc = 0x8028AA00;
                }
            }
            0x8028AA00 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF803F0000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x7C3F)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AA1C;
                } else {
                    cur_pc = 0x8028AA10;
                }
            }
            0x8028AA10 => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC34), n.r[14] as u8);
                cur_pc = 0x8028AA1C;
            }
            0x8028AA1C => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[6] = 0xFFFFFFFF80360000u64;
                n.r[6] = n.r8((n.r[6] as u32).wrapping_add(0x4456)) as u64;
                n.r[4] = ((n.r[15] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028AA34u64;
                n.r[5] = ((n.r[15] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028B734; return;
            }
            0x8028AA34 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[4] = ((n.r[10] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028AA44u64;
                n.r[5] = ((n.r[10] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028B190; return;
            }
            0x8028AA44 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AB08; return;
                } else {
                    cur_pc = 0x8028AA4C;
                }
            }
            0x8028AA4C => {
                cyc += 10;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC75), 0u64 as u8);
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[4] = 0u64;
                n.r[5] = 0u64;
                n.r[6] = n.r[12];
                n.r[31] = 0xFFFFFFFF8028AA74u64;
                n.r[7] = ((n.r[12] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028ADF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028aa74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028AA74 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8028AB08;
                } else {
                    cur_pc = 0x8028AA7C;
                }
            }
            0x8028AA7C => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x9u64;
                let b_taken = n.r[11] != n.r[1];
                if b_taken {
                    cur_pc = 0x8028AAC0;
                } else {
                    cur_pc = 0x8028AA90;
                }
            }
            0x8028AA90 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC75), 0u64 as u8);
                n.r[9] = ((n.r[24] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[9] as u32);
                n.r[4] = 0x1u64;
                n.r[5] = 0x1u64;
                n.r[6] = n.r[24];
                n.r[31] = 0xFFFFFFFF8028AAB8u64;
                n.r[7] = ((n.r[24] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028ADF0; return;
            }
            0x8028AAB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8028AB08;
                } else {
                    cur_pc = 0x8028AAC0;
                }
            }
            0x8028AAC0 => {
                cyc += 10;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC75), 0u64 as u8);
                n.r[25] = ((n.r[8] as u32).wrapping_add(0x3)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                n.r[4] = 0x1u64;
                n.r[5] = 0u64;
                n.r[6] = n.r[8];
                n.r[31] = 0xFFFFFFFF8028AAE8u64;
                n.r[7] = ((n.r[8] as u32).wrapping_add(0x2)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028ADF0; return;
            }
            0x8028AAE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x8028AB08;
                } else {
                    cur_pc = 0x8028AAF0;
                }
            }
            0x8028AAF0 => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w16(n.r[14] as u32, 0u64 as u16);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8((n.r[15] as u32).wrapping_add(0x2), 0u64 as u8);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8((n.r[10] as u32).wrapping_add(0x3), 0u64 as u8);
                cur_pc = 0x8028AB08;
            }
            0x8028AB08 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[12] as u32) as u64;
                n.r[11] = n.r[13] & 0x200u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AB2C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028AB1C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ab1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028AB1C => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC15), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x8028AB34;
                } else {
                    cur_pc = 0x8028AB2C;
                }
            }
            0x8028AB2C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC15), 0u64 as u8);
                cur_pc = 0x8028AB34;
            }
            0x8028AB34 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[9] as u32) as u64;
                n.r[25] = n.r[8] & 0x100u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AB58;
                } else {
                    cur_pc = 0x8028AB48;
                }
            }
            0x8028AB48 => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC16), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x8028AB60;
                } else {
                    cur_pc = 0x8028AB58;
                }
            }
            0x8028AB58 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC16), 0u64 as u8);
                cur_pc = 0x8028AB60;
            }
            0x8028AB60 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[15] as u32) as u64;
                n.r[12] = n.r[10] & 0x800u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AB84;
                } else {
                    cur_pc = 0x8028AB74;
                }
            }
            0x8028AB74 => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC17), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x8028AB8C;
                } else {
                    cur_pc = 0x8028AB84;
                }
            }
            0x8028AB84 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC17), 0u64 as u8);
                cur_pc = 0x8028AB8C;
            }
            0x8028AB8C => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r16(n.r[11] as u32) as u64;
                n.r[9] = n.r[24] & 0x400u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028ABB0; return;
                } else {
                    cur_pc = 0x8028ABA0;
                }
            }
            0x8028ABA0 => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC18), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028ABB8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028ABB0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028abb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028ABB0 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC18), 0u64 as u8);
                cur_pc = 0x8028ABB8;
            }
            0x8028ABB8 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[25] as u32) as u64;
                n.r[15] = n.r[14] & 0x1000u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8028ABDC;
                } else {
                    cur_pc = 0x8028ABCC;
                }
            }
            0x8028ABCC => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC19), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x8028ABE4;
                } else {
                    cur_pc = 0x8028ABDC;
                }
            }
            0x8028ABDC => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC19), 0u64 as u8);
                cur_pc = 0x8028ABE4;
            }
            0x8028ABE4 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[12] as u32) as u64;
                n.r[11] = n.r[13] & 0x20u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AC08;
                } else {
                    cur_pc = 0x8028ABF8;
                }
            }
            0x8028ABF8 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1A), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x8028AC10;
                } else {
                    cur_pc = 0x8028AC08;
                }
            }
            0x8028AC08 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1A), 0u64 as u8);
                cur_pc = 0x8028AC10;
            }
            0x8028AC10 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[9] as u32) as u64;
                n.r[25] = n.r[8] & 0x10u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AC34;
                } else {
                    cur_pc = 0x8028AC24;
                }
            }
            0x8028AC24 => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1B), n.r[14] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AC3C; return;
                } else {
                    cur_pc = 0x8028AC34;
                }
            }
            0x8028AC34 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1B), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x8028AC3C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ac3c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028AC3C => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[15] as u32) as u64;
                n.r[12] = n.r[10] & 0x8000u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AC60;
                } else {
                    cur_pc = 0x8028AC50;
                }
            }
            0x8028AC50 => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1C), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x8028AC68;
                } else {
                    cur_pc = 0x8028AC60;
                }
            }
            0x8028AC60 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1C), 0u64 as u8);
                cur_pc = 0x8028AC68;
            }
            0x8028AC68 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r16(n.r[11] as u32) as u64;
                n.r[9] = n.r[24] & 0x4000u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AC8C;
                } else {
                    cur_pc = 0x8028AC7C;
                }
            }
            0x8028AC7C => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1D), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x8028AC94;
                } else {
                    cur_pc = 0x8028AC8C;
                }
            }
            0x8028AC8C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1D), 0u64 as u8);
                cur_pc = 0x8028AC94;
            }
            0x8028AC94 => {
                cyc += 5;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[14] = n.r16(n.r[25] as u32) as u64;
                n.r[15] = n.r[14] & 0x2u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8028ACB8;
                } else {
                    cur_pc = 0x8028ACA8;
                }
            }
            0x8028ACA8 => {
                cyc += 4;
                n.r[10] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1E), n.r[10] as u8);
                if b_taken {
                    cur_pc = 0x8028ACC0;
                } else {
                    cur_pc = 0x8028ACB8;
                }
            }
            0x8028ACB8 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1E), 0u64 as u8);
                cur_pc = 0x8028ACC0;
            }
            0x8028ACC0 => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[13] = n.r16(n.r[12] as u32) as u64;
                n.r[11] = n.r[13] & 0x4u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028ACE4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028ACD4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028acd4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028ACD4 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1F), n.r[24] as u8);
                if b_taken {
                    cur_pc = 0x8028ACEC;
                } else {
                    cur_pc = 0x8028ACE4;
                }
            }
            0x8028ACE4 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1F), 0u64 as u8);
                cur_pc = 0x8028ACEC;
            }
            0x8028ACEC => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = n.r16(n.r[9] as u32) as u64;
                n.r[25] = n.r[8] & 0x8u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AD10;
                } else {
                    cur_pc = 0x8028AD00;
                }
            }
            0x8028AD00 => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC20), n.r[14] as u8);
                if b_taken {
                    cur_pc = 0x8028AD18;
                } else {
                    cur_pc = 0x8028AD10;
                }
            }
            0x8028AD10 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC20), 0u64 as u8);
                cur_pc = 0x8028AD18;
            }
            0x8028AD18 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[10] = n.r16(n.r[15] as u32) as u64;
                n.r[12] = n.r[10] & 0x1u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AD3C;
                } else {
                    cur_pc = 0x8028AD2C;
                }
            }
            0x8028AD2C => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC21), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x8028AD44;
                } else {
                    cur_pc = 0x8028AD3C;
                }
            }
            0x8028AD3C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC21), 0u64 as u8);
                cur_pc = 0x8028AD44;
            }
            0x8028AD44 => {
                cyc += 5;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[24] = n.r16(n.r[11] as u32) as u64;
                n.r[9] = n.r[24] & 0x2000u64;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AD68; return;
                } else {
                    cur_pc = 0x8028AD58;
                }
            }
            0x8028AD58 => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC22), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AD70; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028AD68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ad68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028AD68 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC22), 0u64 as u8);
                cur_pc = 0x8028AD70;
            }
            0x8028AD70 => {
                cyc += 6;
                n.r[17] = 0xFFFFFFFF80370000u64;
                n.r[17] = n.r8((n.r[17] as u32).wrapping_add(0xC1D)) as u64;
                n.r[25] = if 0u64 < n.r[17] { 1 } else { 0 };
                n.r[17] = n.r[25];
                let b_taken = n.r[17] != 0u64;
                if b_taken {
                    cur_pc = 0x8028AD98;
                } else {
                    cur_pc = 0x8028AD88;
                }
            }
            0x8028AD88 => {
                cyc += 5;
                n.r[17] = 0xFFFFFFFF80370000u64;
                n.r[17] = n.r8((n.r[17] as u32).wrapping_add(0xC22)) as u64;
                n.r[14] = if 0u64 < n.r[17] { 1 } else { 0 };
                n.r[17] = n.r[14];
                cur_pc = 0x8028AD98;
            }
            0x8028AD98 => {
                cyc += 22;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0xC2C)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC23), n.r[17] as u8);
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0xC2D)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC2E), n.r[15] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC2F), n.r[10] as u8);
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x2)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC2C), n.r[13] as u8);
                n.r[11] = n.r8((n.r[12] as u32).wrapping_add(0x3)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_add(0xC2D), n.r[11] as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028adf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028ADF0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[4] as u32);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x1B)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[6] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[7] as u32);
                if b_taken {
                    cur_pc = 0x8028AE28;
                } else {
                    cur_pc = 0x8028AE10;
                }
            }
            0x8028AE10 => {
                cyc += 4;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x7430)) as u64;
                let b_taken = n.r[15] != 0u64;
                if b_taken {
                    cur_pc = 0x8028AE28;
                } else {
                    cur_pc = 0x8028AE20;
                }
            }
            0x8028AE20 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w8(n.r[24] as u32, 0u64 as u8);
                cur_pc = 0x8028AE28;
            }
            0x8028AE28 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x8028AE48;
                } else {
                    cur_pc = 0x8028AE34;
                }
            }
            0x8028AE34 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028AE48u64;
                n.r[4] = n.r16(n.r[8] as u32) as u64;
                n.cycles = cyc; n.pc = 0x8028AFA4; return;
            }
            0x8028AE48 => {
                cyc += 3;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028AE54u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028B190; return;
            }
            0x8028AE54 => {
                cyc += 3;
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x1F)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    cur_pc = 0x8028AE78;
                } else {
                    cur_pc = 0x8028AE60;
                }
            }
            0x8028AE60 => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[5] = n.r8(n.r[10] as u32) as i8 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028AE78u64;
                n.r[6] = n.r8(n.r[11] as u32) as i8 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028B0E8; return;
            }
            0x8028AE78 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ae88(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028AE88 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC27), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC26), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC25), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC24), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC2D), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC2C), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC23), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC22), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC21), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC20), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1F), 0u64 as u8);
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0xC1F)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1E), n.r[14] as u8);
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0xC1E)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1D), n.r[15] as u8);
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0xC1D)) as u64;
                n.cycles = cyc; n.pc = 0x8028AF08; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028af08(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028AF08 => {
                cyc += 33;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1C), n.r[24] as u8);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0xC1C)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1B), n.r[25] as u8);
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0xC1B)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC1A), n.r[8] as u8);
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC1A)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC19), n.r[9] as u8);
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0xC19)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC18), n.r[10] as u8);
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0xC18)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC17), n.r[11] as u8);
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0xC17)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC16), n.r[12] as u8);
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0xC16)) as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC15), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC2A), 0u64 as u16);
                cur_pc = 0x8028AF88;
            }
            0x8028AF88 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC28), 0u64 as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[1] as u32).wrapping_add(0xBC0), 0u32);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let j_tgt = n.r[31] as u32;
                n.w32((n.r[1] as u32).wrapping_add(0xC38), 0u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028AFA4 => {
                cyc += 4;
                n.r[4] = n.r[4] & 0xFFFFu64;
                n.r[14] = n.r[4] & 0x200u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028AFBC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028AFB4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028afb4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028AFB4 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFFFFFFFFB0u64;
                n.w8(n.r[5] as u32, n.r[15] as u8);
                cur_pc = 0x8028AFBC;
            }
            0x8028AFBC => {
                cyc += 3;
                n.r[24] = n.r[4] & 0x100u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AFD0;
                } else {
                    cur_pc = 0x8028AFC8;
                }
            }
            0x8028AFC8 => {
                cyc += 3;
                n.r[25] = 0x50u64;
                n.w8(n.r[5] as u32, n.r[25] as u8);
                cur_pc = 0x8028AFD0;
            }
            0x8028AFD0 => {
                cyc += 3;
                n.r[8] = n.r[4] & 0x4000u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AFE4;
                } else {
                    cur_pc = 0x8028AFDC;
                }
            }
            0x8028AFDC => {
                cyc += 3;
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w8(n.r[6] as u32, n.r[9] as u8);
                cur_pc = 0x8028AFE4;
            }
            0x8028AFE4 => {
                cyc += 3;
                n.r[10] = n.r[4] & 0x8000u64;
                let b_taken = n.r[10] == 0u64;
                if b_taken {
                    cur_pc = 0x8028AFF8;
                } else {
                    cur_pc = 0x8028AFF0;
                }
            }
            0x8028AFF0 => {
                cyc += 3;
                n.r[11] = 0x50u64;
                n.w8(n.r[6] as u32, n.r[11] as u8);
                cur_pc = 0x8028AFF8;
            }
            0x8028AFF8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028B000 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4456)) as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.r[1] = if n.r[15] < 0x6u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B0E0; return;
                } else {
                    cur_pc = 0x8028B018;
                }
            }
            0x8028B018 => {
                cyc += 6;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[1] as u32).wrapping_sub(0x3380)) as i32 as i64 as u64;
                let j_tgt = n.r[15] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b030(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B030 => {
                cyc += 4;
                n.r[24] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (51i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B058;
                } else {
                    cur_pc = 0x8028B040;
                }
            }
            0x8028B040 => {
                cyc += 4;
                n.r[25] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (-50i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028B058;
                } else {
                    cur_pc = 0x8028B050;
                }
            }
            0x8028B050 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[4] as u32, 0u64 as u8);
                if b_taken {
                    cur_pc = 0x8028B088;
                } else {
                    cur_pc = 0x8028B058;
                }
            }
            0x8028B058 => {
                cyc += 4;
                n.r[8] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (51i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028B070;
                } else {
                    cur_pc = 0x8028B068;
                }
            }
            0x8028B068 => {
                cyc += 3;
                n.r[9] = 0x50u64;
                n.w8(n.r[4] as u32, n.r[9] as u8);
                cur_pc = 0x8028B070;
            }
            0x8028B070 => {
                cyc += 4;
                n.r[10] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (-50i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B088;
                } else {
                    cur_pc = 0x8028B080;
                }
            }
            0x8028B080 => {
                cyc += 3;
                n.r[11] = 0xFFFFFFFFFFFFFFB0u64;
                n.w8(n.r[4] as u32, n.r[11] as u8);
                cur_pc = 0x8028B088;
            }
            0x8028B088 => {
                cyc += 4;
                n.r[12] = n.r8(n.r[5] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (51i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B0B0; return;
                } else {
                    cur_pc = 0x8028B098;
                }
            }
            0x8028B098 => {
                cyc += 4;
                n.r[13] = n.r8(n.r[5] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (-50i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B0B0; return;
                } else {
                    cur_pc = 0x8028B0A8;
                }
            }
            0x8028B0A8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.w8(n.r[5] as u32, 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b0b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B0B0 => {
                cyc += 4;
                n.r[14] = n.r8(n.r[5] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (51i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028B0C8;
                } else {
                    cur_pc = 0x8028B0C0;
                }
            }
            0x8028B0C0 => {
                cyc += 3;
                n.r[15] = 0x50u64;
                n.w8(n.r[5] as u32, n.r[15] as u8);
                cur_pc = 0x8028B0C8;
            }
            0x8028B0C8 => {
                cyc += 4;
                n.r[24] = n.r8(n.r[5] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (-50i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B0E0;
                } else {
                    cur_pc = 0x8028B0D8;
                }
            }
            0x8028B0D8 => {
                cyc += 3;
                n.r[25] = 0xFFFFFFFFFFFFFFB0u64;
                n.w8(n.r[5] as u32, n.r[25] as u8);
                cur_pc = 0x8028B0E0;
            }
            0x8028B0E0 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028B0E8 => {
                cyc += 7;
                n.r[14] = n.r16(n.r[4] as u32) as u64;
                n.r[5] = ((n.r[5] as u32) << 24) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) << 24) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x200u64;
                n.r[6] = ((n.r[6] as i32) >> 24) as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                n.r[5] = ((n.r[5] as i32) >> 24) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8028B11C;
                } else {
                    cur_pc = 0x8028B104;
                }
            }
            0x8028B104 => {
                cyc += 3;
                n.r[1] = if (n.r[5] as i64) < (-50i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B11C;
                } else {
                    cur_pc = 0x8028B110;
                }
            }
            0x8028B110 => {
                cyc += 4;
                n.r[24] = n.r16(n.r[4] as u32) as u64;
                n.r[25] = n.r[24] | 0x200u64;
                n.w16(n.r[4] as u32, n.r[25] as u16);
                cur_pc = 0x8028B11C;
            }
            0x8028B11C => {
                cyc += 4;
                n.r[8] = n.r16(n.r[4] as u32) as u64;
                n.r[9] = n.r[8] & 0x100u64;
                let b_taken = n.r[9] != 0u64;
                n.r[1] = if (n.r[5] as i64) < (51i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B140; return;
                } else {
                    cur_pc = 0x8028B12C;
                }
            }
            0x8028B12C => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B140; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028B134; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b134(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B134 => {
                cyc += 4;
                n.r[10] = n.r16(n.r[4] as u32) as u64;
                n.r[11] = n.r[10] | 0x100u64;
                n.w16(n.r[4] as u32, n.r[11] as u16);
                cur_pc = 0x8028B140;
            }
            0x8028B140 => {
                cyc += 4;
                n.r[12] = n.r16(n.r[4] as u32) as u64;
                n.r[13] = n.r[12] & 0x8000u64;
                let b_taken = n.r[13] != 0u64;
                n.r[1] = if (n.r[6] as i64) < (51i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8028B164;
                } else {
                    cur_pc = 0x8028B150;
                }
            }
            0x8028B150 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028B164;
                } else {
                    cur_pc = 0x8028B158;
                }
            }
            0x8028B158 => {
                cyc += 4;
                n.r[14] = n.r16(n.r[4] as u32) as u64;
                n.r[15] = n.r[14] | 0x8000u64;
                n.w16(n.r[4] as u32, n.r[15] as u16);
                cur_pc = 0x8028B164;
            }
            0x8028B164 => {
                cyc += 4;
                n.r[24] = n.r16(n.r[4] as u32) as u64;
                n.r[25] = n.r[24] & 0x4000u64;
                let b_taken = n.r[25] != 0u64;
                n.r[1] = if (n.r[6] as i64) < (-50i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8028B188;
                } else {
                    cur_pc = 0x8028B174;
                }
            }
            0x8028B174 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B188;
                } else {
                    cur_pc = 0x8028B17C;
                }
            }
            0x8028B17C => {
                cyc += 4;
                n.r[8] = n.r16(n.r[4] as u32) as u64;
                n.r[9] = n.r[8] | 0x4000u64;
                n.w16(n.r[4] as u32, n.r[9] as u16);
                cur_pc = 0x8028B188;
            }
            0x8028B188 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028B190 => {
                cyc += 4;
                n.r[14] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (10i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B1B4; return;
                } else {
                    cur_pc = 0x8028B1A0;
                }
            }
            0x8028B1A0 => {
                cyc += 4;
                n.r[15] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (-9i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B1B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028B1B0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b1b0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B1B0 => {
                cyc += 2;
                n.w8(n.r[4] as u32, 0u64 as u8);
                cur_pc = 0x8028B1B4;
            }
            0x8028B1B4 => {
                cyc += 4;
                n.r[24] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (81i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028B1CC;
                } else {
                    cur_pc = 0x8028B1C4;
                }
            }
            0x8028B1C4 => {
                cyc += 3;
                n.r[25] = 0x50u64;
                n.w8(n.r[4] as u32, n.r[25] as u8);
                cur_pc = 0x8028B1CC;
            }
            0x8028B1CC => {
                cyc += 4;
                n.r[8] = n.r8(n.r[4] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (-80i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B1E4;
                } else {
                    cur_pc = 0x8028B1DC;
                }
            }
            0x8028B1DC => {
                cyc += 3;
                n.r[9] = 0xFFFFFFFFFFFFFFB0u64;
                n.w8(n.r[4] as u32, n.r[9] as u8);
                cur_pc = 0x8028B1E4;
            }
            0x8028B1E4 => {
                cyc += 4;
                n.r[10] = n.r8(n.r[5] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (10i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B208;
                } else {
                    cur_pc = 0x8028B1F4;
                }
            }
            0x8028B1F4 => {
                cyc += 4;
                n.r[11] = n.r8(n.r[5] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (-9i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028B208;
                } else {
                    cur_pc = 0x8028B204;
                }
            }
            0x8028B204 => {
                cyc += 2;
                n.w8(n.r[5] as u32, 0u64 as u8);
                cur_pc = 0x8028B208;
            }
            0x8028B208 => {
                cyc += 4;
                n.r[12] = n.r8(n.r[5] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (81i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B220; return;
                } else {
                    cur_pc = 0x8028B218;
                }
            }
            0x8028B218 => {
                cyc += 3;
                n.r[13] = 0x50u64;
                n.w8(n.r[5] as u32, n.r[13] as u8);
                n.cycles = cyc; n.pc = 0x8028B220; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b220(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B220 => {
                cyc += 4;
                n.r[14] = n.r8(n.r[5] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (-80i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B238;
                } else {
                    cur_pc = 0x8028B230;
                }
            }
            0x8028B230 => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFFFFFFFFB0u64;
                n.w8(n.r[5] as u32, n.r[15] as u8);
                cur_pc = 0x8028B238;
            }
            0x8028B238 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028B240 => {
                cyc += 17;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80300000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_add(0xFFFFDB18)) as i32 as i64 as u64;
                n.r[1] = n.r32(n.r[15] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32(n.r[14] as u32, n.r[1] as u32);
                n.r[1] = n.r32((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[9] = 0xFFFFFFFF80310000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x8), n.r[1] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFCC2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x1C), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), 0u32);
                cur_pc = 0x8028B280;
            }
            0x8028B280 => {
                cyc += 12;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_add(0x4456)) as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x24DC)) as i32 as i64 as u64;
                n.r[25] = 0x1u64;
                n.r[24] = ((n.r[25] as u32) << (n.r[13] as u32 & 31)) as i32 as i64 as u64;
                n.r[14] = n.r[12] & n.r[24];
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B2BC; return;
                } else {
                    cur_pc = 0x8028B2B0;
                }
            }
            0x8028B2B0 => {
                cyc += 3;
                n.r[15] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B2C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028B2BC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b2bc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B2BC => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                cur_pc = 0x8028B2C8;
            }
            0x8028B2C8 => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B2E4;
                } else {
                    cur_pc = 0x8028B2D8;
                }
            }
            0x8028B2D8 => {
                cyc += 3;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B280; return;
                } else {
                    cur_pc = 0x8028B2E4;
                }
            }
            0x8028B2E4 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B310; return;
                } else {
                    cur_pc = 0x8028B2F0;
                }
            }
            0x8028B2F0 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFCC70)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFCC68)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCC3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B310u64;
                n.r[7] = 0x203u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b310(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B310 => {
                cyc += 33;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x2E18), n.r[13] as u32);
                n.w32((n.r[24] as u32).wrapping_add(0x2E1C), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x5804)) as i32 as i64 as u64;
                n.r[10] = 0x13u64;
                n.w32((n.r[9] as u32).wrapping_add(0x2E34), n.r[8] as u32);
                n.w16((n.r[11] as u32).wrapping_add(0x2E2E), n.r[10] as u16);
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4BE0)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4456)) as u64;
                n.r[1] = 0x10000u64;
                n.r[1] = n.r[1] | 0x205u64;
                n.r[15] = 0x1u64;
                n.r[24] = n.r[12] ^ n.r[1];
                n.r[8] = ((n.r[15] as u32) << (n.r[14] as u32 & 31)) as i32 as i64 as u64;
                n.r[9] = n.r[24] & n.r[8];
                cur_pc = 0x8028B390;
            }
            0x8028B390 => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B3AC; return;
                } else {
                    cur_pc = 0x8028B398;
                }
            }
            0x8028B398 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[10] = 0x1A8u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[11] as u32).wrapping_add(0x9B8), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B3BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028B3AC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b3ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B3AC => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[25] = 0x1A7u64;
                n.w16((n.r[13] as u32).wrapping_add(0x9B8), n.r[25] as u16);
                cur_pc = 0x8028B3BC;
            }
            0x8028B3BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8028B3C4u64;
                n.r[4] = 0x8058u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8028B3C4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028B3E0 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x24D0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x24CC)) as i32 as i64 as u64;
                cur_pc = 0x8028B3F0;
            }
            0x8028B3F0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[15] = n.r32(n.r[14] as u32) as i32 as i64 as u64;
                n.r[4] = 0x1u64;
                n.r[8] = ((n.r[15] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B410u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[8] as u32);
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x8028B410 => {
                cyc += 4;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0xC50)) as u64;
                let b_taken = n.r[9] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B4B4; return;
                } else {
                    cur_pc = 0x8028B420;
                }
            }
            0x8028B420 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF801E0000u64;
                n.r[5] = 0x30000u64;
                n.r[5] = n.r[5] | 0x7D00u64;
                n.r[31] = 0xFFFFFFFF8028B434u64;
                n.r[4] = n.r[4] | 0x7000u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            0x8028B434 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF801E0000u64;
                n.r[5] = 0x30000u64;
                n.r[5] = n.r[5] | 0x7D00u64;
                n.r[31] = 0xFFFFFFFF8028B448u64;
                n.r[4] = n.r[4] | 0x7000u64;
                n.cycles = cyc; n.pc = 0x802DB730; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b448(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B448 => {
                cyc += 12;
                n.r[10] = 0xFFFFFFFF80300000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x24D0)) as i32 as i64 as u64;
                n.r[5] = 0xFFFFFFFF801E0000u64;
                n.r[11] = 0xAu64;
                n.r[12] = 0x1u64;
                n.r[4] = n.r32(n.r[10] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.r[5] = n.r[5] | 0x7000u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B478u64;
                n.r[7] = 0xDu64;
                n.cycles = cyc; n.pc = 0x8028B4C4; return;
            }
            0x8028B478 => {
                cyc += 8;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF801E0000u64;
                n.r[14] = 0x30000u64;
                n.r[14] = n.r[14] | 0x7D00u64;
                n.r[1] = n.r[1] | 0x7000u64;
                n.r[4] = ((n.r[13] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B498u64;
                n.r[5] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802DB7B0; return;
            }
            0x8028B498 => {
                cyc += 4;
                n.r[24] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[31] = 0xFFFFFFFF8028B4A8u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC50), n.r[24] as u8);
                n.cycles = cyc; n.pc = 0x801F57B0; return;
            }
            0x8028B4A8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF8028B4B4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFCCA0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8028B4B4 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028B4C4 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFB8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[7] as u32);
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x57)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[5] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                let b_taken = n.r[15] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B4FC; return;
                } else {
                    cur_pc = 0x8028B4F0;
                }
            }
            0x8028B4F0 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B50C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028B4FC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b4fc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B4FC => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80210000u64;
                n.r[25] = n.r[25] | 0xED00u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x8028B514;
                } else {
                    cur_pc = 0x8028B50C;
                }
            }
            0x8028B50C => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[8] as u32);
                cur_pc = 0x8028B514;
            }
            0x8028B514 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B524u64;
                n.r[5] = n.r32(n.r[9] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D6740; return;
            }
            0x8028B524 => {
                cyc += 8;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                n.r[12] = n.r32(n.r[11] as u32) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) >> 14) as i32 as i64 as u64;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B5C8; return;
                } else {
                    cur_pc = 0x8028B544;
                }
            }
            0x8028B544 => {
                cyc += 13;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80310000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0x4000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.r[5] = 0u64;
                n.r[6] = 0u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B578u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x8028B578 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8028B58Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b58c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B58C => {
                cyc += 15;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x4000)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x4000)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                n.r[14] = n.r32(n.r[13] as u32) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) >> 14) as i32 as i64 as u64;
                n.r[1] = if n.r[12] < n.r[15] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B544; return;
                } else {
                    cur_pc = 0x8028B5C8;
                }
            }
            0x8028B5C8 => {
                cyc += 7;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[25] = n.r32(n.r[24] as u32) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) >> 14) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 14) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                let b_taken = n.r[10] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[10] as u32);
                if b_taken {
                    cur_pc = 0x8028B628;
                } else {
                    cur_pc = 0x8028B5E4;
                }
            }
            0x8028B5E4 => {
                cyc += 12;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80310000u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xC58)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[13] as u32);
                n.r[5] = 0u64;
                n.r[6] = 0u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF8028B614u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x802DA2F0; return;
            }
            0x8028B614 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x50A0)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8028B628u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x8028B628 => {
                cyc += 4;
                n.r[16] = n.r8((n.r[29] as u32).wrapping_add(0x5F)) as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B648; return;
                } else {
                    cur_pc = 0x8028B638;
                }
            }
            0x8028B638 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B690; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028B640; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b640(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B640 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B6D8; return;
                } else {
                    cur_pc = 0x8028B648;
                }
            }
            0x8028B648 => {
                cyc += 3;
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0x57)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B668;
                } else {
                    cur_pc = 0x8028B654;
                }
            }
            0x8028B654 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80040000u64;
                n.r[6] = n.r[6] | 0xB400u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B668u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025C230; return;
            }
            0x8028B668 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B6D8; return;
                } else {
                    cur_pc = 0x8028B674;
                }
            }
            0x8028B674 => {
                cyc += 5;
                n.r[6] = 0xFFFFFFFF80040000u64;
                n.r[6] = n.r[6] | 0xB400u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B688u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025C230; return;
            }
            0x8028B688 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B6D8; return;
                } else {
                    cur_pc = 0x8028B690;
                }
            }
            0x8028B690 => {
                cyc += 3;
                n.r[15] = n.r8((n.r[29] as u32).wrapping_add(0x57)) as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B6B4;
                } else {
                    cur_pc = 0x8028B69C;
                }
            }
            0x8028B69C => {
                cyc += 6;
                n.r[6] = 0xFFFFFFFF80040000u64;
                n.r[6] = n.r[6] | 0xB400u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B6B4u64;
                n.r[7] = n.r[15];
                n.cycles = cyc; n.pc = 0x802C4070; return;
            }
            0x8028B6B4 => {
                cyc += 3;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                let b_taken = n.r[24] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B6D8; return;
                } else {
                    cur_pc = 0x8028B6C0;
                }
            }
            0x8028B6C0 => {
                cyc += 6;
                n.r[6] = 0xFFFFFFFF80040000u64;
                n.r[6] = n.r[6] | 0xB400u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B6D8u64;
                n.r[7] = n.r[24];
                n.cycles = cyc; n.pc = 0x802C4070; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b6d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B6D8 => {
                cyc += 3;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x57)) as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x8028B6F0;
                } else {
                    cur_pc = 0x8028B6E4;
                }
            }
            0x8028B6E4 => {
                cyc += 3;
                n.r[25] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B704;
                } else {
                    cur_pc = 0x8028B6F0;
                }
            }
            0x8028B6F0 => {
                cyc += 6;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w32(n.r[13] as u32, n.r[10] as u32);
                cur_pc = 0x8028B704;
            }
            0x8028B704 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028B720 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC75), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let j_tgt = n.r[31] as u32;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF6), 0u64 as u8);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b734(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B734 => {
                cyc += 24;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0xC70)) as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = (0u32.wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x7FF0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[17] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[16] as u32);
                n.w16((n.r[29] as u32).wrapping_add(0x30), n.r[25] as u16);
                n.r[9] = n.r8(n.r[8] as u32) as i8 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x37), n.r[9] as u8);
                n.r[11] = n.r8(n.r[10] as u32) as i8 as i64 as u64;
                n.r[4] = 0u64;
                n.r[6] = n.r[9];
                n.w8((n.r[29] as u32).wrapping_add(0x36), n.r[11] as u8);
                n.r[31] = 0xFFFFFFFF8028B794u64;
                n.r[7] = (0u32.wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028BBF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b794(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B794 => {
                cyc += 33;
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 4, 0, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(2, 8, 4, 6);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3350));
                n.r[1] = 0x40E00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.fpu_lwc1(6, (n.r[1] as u32).wrapping_add(0x4414));
                n.fpu_mtc1(18, 0u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(3, 16, 8, 10);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3348));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as i8 as i64 as u64;
                n.fpu_s(33, 8, 6, 0);
                n.r[9] = n.r8((n.r[29] as u32).wrapping_add(0x36)) as i8 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[8] as u32);
                n.r[10] = n.lo;
                n.multu(n.r[9] as u32, n.r[9] as u32);
                n.r[11] = n.lo;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_d(0, 4, 16, 18);
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3340));
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(0, 16, 8, 10);
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x3338));
                n.r[1] = 0x40F00000u64;
                n.cycles = cyc; n.pc = 0x8028B814; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b814(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B814 => {
                cyc += 18;
                n.fpu_d(1, 6, 18, 16);
                n.fpu_mtc1(18, 0u32);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_d(3, 10, 6, 8);
                n.fpu_d(2, 16, 10, 18);
                n.fpu_d(13, 6, 16, 0);
                n.r[13] = n.fpu_mfc1(6);
                n.fpu_mtc1(6, n.r[12] as u32);
                n.r[14] = ((n.r[13] as u32) << 16) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as i32) >> 16) as i64 as u64;
                n.fpu_mtc1(8, n.r[15] as u32);
                n.fpu_w(32, 12, 6);
                n.fpu_w(33, 10, 8);
                n.fpu_d(0, 18, 4, 10);
                n.fpu_d(13, 16, 18, 0);
                n.r[25] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF8028B85Cu64;
                n.w16((n.r[29] as u32).wrapping_add(0x34), n.r[25] as u16);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x8028B85C => {
                cyc += 14;
                n.fpu_s(13, 8, 0, 0);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.fpu_mfc1(8);
                n.w16((n.r[29] as u32).wrapping_add(0x32), n.r[14] as u16);
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x32)) as i16 as i64 as u64;
                n.w8(n.r[24] as u32, n.r[15] as u8);
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0xC75)) as u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC74), 0u64 as u8);
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                n.w16((n.r[29] as u32).wrapping_add(0x2E), 0u64 as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B918; return;
                } else {
                    cur_pc = 0x8028B894;
                }
            }
            0x8028B894 => {
                cyc += 8;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC76)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x30)) as i16 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as i32) >> 16) as i64 as u64;
                let b_taken = (n.r[12] as i64) <= 0;
                n.w16((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B8C4; return;
                } else {
                    cur_pc = 0x8028B8B4;
                }
            }
            0x8028B8B4 => {
                cyc += 4;
                n.r[17] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                n.r[13] = ((n.r[17] as i32) >> 16) as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.r[17] = n.r[13];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B8CC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028B8C4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b8c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B8C4 => {
                cyc += 3;
                n.r[17] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.r[17] = (0u32.wrapping_sub(n.r[17] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8028B8CC;
            }
            0x8028B8CC => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[14] = n.r16((n.r[14] as u32).wrapping_add(0xC72)) as i16 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8028B8E8;
                } else {
                    cur_pc = 0x8028B8E0;
                }
            }
            0x8028B8E0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = n.r[15];
                if b_taken {
                    cur_pc = 0x8028B8FC;
                } else {
                    cur_pc = 0x8028B8E8;
                }
            }
            0x8028B8E8 => {
                cyc += 6;
                n.r[16] = 0xFFFFFFFF80370000u64;
                n.r[16] = n.r16((n.r[16] as u32).wrapping_add(0xC72)) as i16 as i64 as u64;
                n.r[24] = ((n.r[16] as u32) << 4) as i32 as i64 as u64;
                n.r[16] = n.r[24];
                n.r[16] = (0u32.wrapping_sub(n.r[16] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8028B8FC;
            }
            0x8028B8FC => {
                cyc += 3;
                n.r[1] = if (n.r[16] as i64) < (n.r[17] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                if b_taken {
                    cur_pc = 0x8028B90C;
                } else {
                    cur_pc = 0x8028B908;
                }
            }
            0x8028B908 => {
                cyc += 2;
                n.w8((n.r[1] as u32).wrapping_add(0xC75), 0u64 as u8);
                cur_pc = 0x8028B90C;
            }
            0x8028B90C => {
                cyc += 3;
                n.r[25] = 0x200u64;
                let b_taken = 0u64 == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), n.r[25] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B9C8; return;
                } else {
                    cur_pc = 0x8028B918;
                }
            }
            0x8028B918 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[9] = n.r8(n.r[8] as u32) as i8 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (11i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B948; return;
                } else {
                    cur_pc = 0x8028B92C;
                }
            }
            0x8028B92C => {
                cyc += 6;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xC74)) as i32 as i64 as u64;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x30)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8028B944u64;
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x43)) as u64;
                n.cycles = cyc; n.pc = 0x8028BA1C; return;
            }
            0x8028B944 => {
                cyc += 2;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), n.r[2] as u16);
                n.cycles = cyc; n.pc = 0x8028B948; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b948(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B948 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0xC74)) as i8 as i64 as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B988;
                } else {
                    cur_pc = 0x8028B958;
                }
            }
            0x8028B958 => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r16((n.r[12] as u32).wrapping_add(0x443C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (40i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B988;
                } else {
                    cur_pc = 0x8028B96C;
                }
            }
            0x8028B96C => {
                cyc += 7;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0x1u64;
                n.w16((n.r[1] as u32).wrapping_add(0xC76), n.r[10] as u16);
                n.r[1] = 0xFFFFFFFF80370000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0xC75), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x8028B9C8;
                } else {
                    cur_pc = 0x8028B988;
                }
            }
            0x8028B988 => {
                cyc += 4;
                n.r[14] = 0xFFFFFFFF803F0000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x2BF6)) as u64;
                let b_taken = n.r[14] == 0u64;
                if b_taken {
                    cur_pc = 0x8028B9C8;
                } else {
                    cur_pc = 0x8028B998;
                }
            }
            0x8028B998 => {
                cyc += 5;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x34)) as i16 as i64 as u64;
                n.r[25] = 0x7FFu64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let b_taken = (n.r[15] as i64) >= 0;
                n.r[24] = ((n.r[15] as i32) >> 4) as i64 as u64;
                if b_taken {
                    cur_pc = 0x8028B9B4;
                } else {
                    cur_pc = 0x8028B9AC;
                }
            }
            0x8028B9AC => {
                cyc += 3;
                n.r[1] = ((n.r[15] as u32).wrapping_add(0xF)) as i32 as i64 as u64;
                n.r[24] = ((n.r[1] as i32) >> 4) as i64 as u64;
                cur_pc = 0x8028B9B4;
            }
            0x8028B9B4 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.r[8] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x2BF8), n.r[8] as u16);
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[9] as u32, 0u64 as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BA08; return;
                } else {
                    cur_pc = 0x8028B9C8;
                }
            }
            0x8028B9C8 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x200u64;
                n.w8(n.r[11] as u32, 0u64 as u8);
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028B9EC; return;
                } else {
                    cur_pc = 0x8028B9E0;
                }
            }
            0x8028B9E0 => {
                cyc += 4;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFB0u64;
                n.w8(n.r[13] as u32, n.r[10] as u8);
                n.cycles = cyc; n.pc = 0x8028B9EC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028b9ec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028B9EC => {
                cyc += 4;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as u64;
                n.r[1] = 0x100u64;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8028BA08;
                } else {
                    cur_pc = 0x8028B9FC;
                }
            }
            0x8028B9FC => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[15] = 0x50u64;
                n.w8(n.r[25] as u32, n.r[15] as u8);
                cur_pc = 0x8028BA08;
            }
            0x8028BA08 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[17] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028BA1C => {
                cyc += 3;
                n.r[15] = 0xFFFFFFFF803F0000u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x2C00)) as i16 as i64 as u64;
                cur_pc = 0x8028BA24;
            }
            0x8028BA24 => {
                cyc += 9;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32) << 16) as i32 as i64 as u64;
                n.r[14] = 0x5Au64;
                n.r[5] = ((n.r[5] as i32) >> 16) as i64 as u64;
                n.r[4] = ((n.r[4] as i32) >> 16) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[7] as u32);
                let b_taken = (n.r[15] as i64) <= 0;
                n.w16((n.r[29] as u32).wrapping_add(0x8), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x8028BA50;
                } else {
                    cur_pc = 0x8028BA48;
                }
            }
            0x8028BA48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BA5C; return;
                } else {
                    cur_pc = 0x8028BA50;
                }
            }
            0x8028BA50 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803F0000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x2C00)) as i16 as i64 as u64;
                n.r[8] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028BA5C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028ba5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028BA5C => {
                cyc += 17;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x8)) as u64;
                n.r[25] = 0x78u64;
                n.r[1] = 0xC8u64;
                n.r[10] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[10] as u32);
                n.r[13] = 0x78u64;
                n.r[11] = n.lo;
                n.div(n.r[11] as i32, n.r[1] as i32);
                n.r[12] = n.lo;
                n.r[14] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as i32) >> 16) as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[24] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0xA), n.r[14] as u16);
                if b_taken {
                    cur_pc = 0x8028BAA8;
                } else {
                    cur_pc = 0x8028BAA0;
                }
            }
            0x8028BAA0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[24];
                if b_taken {
                    cur_pc = 0x8028BAAC;
                } else {
                    cur_pc = 0x8028BAA8;
                }
            }
            0x8028BAA8 => {
                cyc += 2;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                cur_pc = 0x8028BAAC;
            }
            0x8028BAAC => {
                cyc += 10;
                n.r[10] = ((n.r[8] as u32) << 16) as i32 as i64 as u64;
                n.r[1] = 0x2D0u64;
                n.div(n.r[10] as i32, n.r[1] as i32);
                n.r[11] = n.lo;
                n.r[13] = 0x8000u64;
                n.r[12] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xC), n.r[12] as u16);
                n.r[14] = n.r8(n.r[6] as u32) as i8 as i64 as u64;
                let b_taken = n.r[14] == 0u64;
                n.r[1] = 0x8000u64;
                if b_taken {
                    cur_pc = 0x8028BAE8;
                } else {
                    cur_pc = 0x8028BAD4;
                }
            }
            0x8028BAD4 => {
                cyc += 6;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32) << 16) as i32 as i64 as u64;
                n.r[4] = n.r[15];
                n.r[25] = ((n.r[4] as i32) >> 16) as i64 as u64;
                n.r[4] = n.r[25];
                cur_pc = 0x8028BAE8;
            }
            0x8028BAE8 => {
                cyc += 6;
                n.r[24] = ((n.r[5] as u32).wrapping_sub(n.r[4] as u32)) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0xE), n.r[24] as u16);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                let b_taken = (n.r[10] as i64) <= 0;
                n.w16((n.r[1] as u32).wrapping_add(0x7C34), n.r[10] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BB08; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028BB00; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028bb00(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028BB00 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[9] = n.r[10];
                if b_taken {
                    cur_pc = 0x8028BB10;
                } else {
                    cur_pc = 0x8028BB08;
                }
            }
            0x8028BB08 => {
                cyc += 3;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[9] = (0u32.wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8028BB10;
            }
            0x8028BB10 => {
                cyc += 5;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC72)) as i16 as i64 as u64;
                n.r[11] = ((n.r[13] as u32) << 4) as i32 as i64 as u64;
                let b_taken = (n.r[11] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8028BB2C;
                } else {
                    cur_pc = 0x8028BB24;
                }
            }
            0x8028BB24 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[11];
                if b_taken {
                    cur_pc = 0x8028BB40;
                } else {
                    cur_pc = 0x8028BB2C;
                }
            }
            0x8028BB2C => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_add(0xC72)) as i16 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = n.r[12];
                n.r[8] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8028BB40;
            }
            0x8028BB40 => {
                cyc += 3;
                n.r[1] = if (n.r[8] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028BB58;
                } else {
                    cur_pc = 0x8028BB4C;
                }
            }
            0x8028BB4C => {
                cyc += 4;
                n.r[14] = 0x1u64;
                n.r[1] = 0xFFFFFFFF803F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2BF6), n.r[14] as u8);
                cur_pc = 0x8028BB58;
            }
            0x8028BB58 => {
                cyc += 3;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                let b_taken = (n.r[15] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8028BB6C;
                } else {
                    cur_pc = 0x8028BB64;
                }
            }
            0x8028BB64 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = n.r[15];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BB74; return;
                } else {
                    cur_pc = 0x8028BB6C;
                }
            }
            0x8028BB6C => {
                cyc += 3;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[8] = (0u32.wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028BB74; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028bb74(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028BB74 => {
                cyc += 4;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xC)) as u64;
                n.r[1] = if (n.r[25] as i64) < (n.r[8] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028BBB0;
                } else {
                    cur_pc = 0x8028BB84;
                }
            }
            0x8028BB84 => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r16((n.r[24] as u32).wrapping_add(0x443C)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (40i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028BBB0;
                } else {
                    cur_pc = 0x8028BB98;
                }
            }
            0x8028BB98 => {
                cyc += 6;
                n.r[10] = n.r8(n.r[6] as u32) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[2] = 0u64;
                n.r[13] = n.r[10] ^ n.r[1];
                let b_taken = 0u64 == 0u64;
                n.w8(n.r[6] as u32, n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x8028BBEC;
                } else {
                    cur_pc = 0x8028BBB0;
                }
            }
            0x8028BBB0 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[11] = n.r16((n.r[11] as u32).wrapping_add(0xC72)) as i16 as i64 as u64;
                let b_taken = (n.r[11] as i64) < 0;
                if b_taken {
                    cur_pc = 0x8028BBC8;
                } else {
                    cur_pc = 0x8028BBC0;
                }
            }
            0x8028BBC0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[8] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8028BBCC;
                } else {
                    cur_pc = 0x8028BBC8;
                }
            }
            0x8028BBC8 => {
                cyc += 2;
                n.r[8] = 0xFFFFFFFFFFFFFFFFu64;
                cur_pc = 0x8028BBCC;
            }
            0x8028BBCC => {
                cyc += 5;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[12] as u32);
                n.r[14] = n.lo;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8028BBE8;
                } else {
                    cur_pc = 0x8028BBE0;
                }
            }
            0x8028BBE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x100u64;
                if b_taken {
                    cur_pc = 0x8028BBEC;
                } else {
                    cur_pc = 0x8028BBE8;
                }
            }
            0x8028BBE8 => {
                cyc += 2;
                n.r[2] = 0x200u64;
                cur_pc = 0x8028BBEC;
            }
            0x8028BBEC => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028bbf4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028BBF4 => {
                cyc += 10;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[6] as u32);
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[5] as u32);
                n.r[1] = if (n.r[14] as i64) < (n.r[15] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[7] as u32);
                if b_taken {
                    cur_pc = 0x8028BC64;
                } else {
                    cur_pc = 0x8028BC1C;
                }
            }
            0x8028BC1C => {
                cyc += 5;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028BC64;
                } else {
                    cur_pc = 0x8028BC30;
                }
            }
            0x8028BC30 => {
                cyc += 7;
                n.r[8] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[9] as u32);
                n.fpu_mtc1(4, n.r[8] as u32);
                n.fpu_w(32, 14, 6);
                n.r[31] = 0xFFFFFFFF8028BC4Cu64;
                n.fpu_w(32, 12, 4);
                n.cycles = cyc; n.pc = 0x8028BD88; return;
            }
            0x8028BC4C => {
                cyc += 6;
                n.r[1] = 0x42B40000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(0, 10, 0, 8);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BD74; return;
                } else {
                    cur_pc = 0x8028BC64;
                }
            }
            0x8028BC64 => {
                cyc += 5;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[11] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BCC0; return;
                } else {
                    cur_pc = 0x8028BC78;
                }
            }
            0x8028BC78 => {
                cyc += 5;
                n.r[12] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (n.r[13] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BCC0; return;
                } else {
                    cur_pc = 0x8028BC8C;
                }
            }
            0x8028BC8C => {
                cyc += 7;
                n.r[24] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[10] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[25] as u32);
                n.fpu_mtc1(16, n.r[24] as u32);
                n.fpu_w(32, 14, 18);
                n.r[31] = 0xFFFFFFFF8028BCA8u64;
                n.fpu_w(32, 12, 16);
                n.cycles = cyc; n.pc = 0x8028BD88; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028bca8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028BCA8 => {
                cyc += 6;
                n.r[1] = 0x42B40000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.fpu_s(1, 6, 4, 0);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BD74; return;
                } else {
                    cur_pc = 0x8028BCC0;
                }
            }
            0x8028BCC0 => {
                cyc += 5;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (n.r[14] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028BD1C;
                } else {
                    cur_pc = 0x8028BCD4;
                }
            }
            0x8028BCD4 => {
                cyc += 5;
                n.r[15] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (n.r[9] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028BD1C;
                } else {
                    cur_pc = 0x8028BCE8;
                }
            }
            0x8028BCE8 => {
                cyc += 7;
                n.r[13] = ((n.r[9] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[12] as u32);
                n.fpu_mtc1(8, n.r[13] as u32);
                n.fpu_w(32, 14, 10);
                n.r[31] = 0xFFFFFFFF8028BD04u64;
                n.fpu_w(32, 12, 8);
                n.cycles = cyc; n.pc = 0x8028BD88; return;
            }
            0x8028BD04 => {
                cyc += 6;
                n.r[1] = 0x43870000u64;
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_s(0, 18, 0, 16);
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x1C));
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BD74; return;
                } else {
                    cur_pc = 0x8028BD1C;
                }
            }
            0x8028BD1C => {
                cyc += 5;
                n.r[24] = n.r16((n.r[29] as u32).wrapping_add(0x2A)) as i16 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x22)) as i16 as i64 as u64;
                n.r[1] = if (n.r[24] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BD74; return;
                } else {
                    cur_pc = 0x8028BD30;
                }
            }
            0x8028BD30 => {
                cyc += 5;
                n.r[11] = n.r16((n.r[29] as u32).wrapping_add(0x2E)) as i16 as i64 as u64;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0x26)) as i16 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (n.r[25] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BD74; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028BD44; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028bd44(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028BD44 => {
                cyc += 7;
                n.r[9] = ((n.r[11] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(6, n.r[15] as u32);
                n.fpu_mtc1(4, n.r[9] as u32);
                n.fpu_w(32, 14, 6);
                n.r[31] = 0xFFFFFFFF8028BD60u64;
                n.fpu_w(32, 12, 4);
                n.cycles = cyc; n.pc = 0x8028BD88; return;
            }
            0x8028BD60 => {
                cyc += 6;
                n.r[1] = 0x43870000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_s(1, 10, 8, 0);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x1C));
                cur_pc = 0x8028BD74;
            }
            0x8028BD74 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_lwc1(0, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028BD88 => {
                cyc += 11;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE0)) as i32 as i64 as u64;
                n.fpu_swc1(12, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_mtc1(9, 0u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 6, 4, 0);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.fpu_d(50, 0, 6, 8);
                n.fpu_swc1(14, (n.r[29] as u32).wrapping_add(0x24));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BDE0; return;
                } else {
                    cur_pc = 0x8028BDB4;
                }
            }
            0x8028BDB4 => {
                cyc += 8;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_mtc1(19, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 16, 10, 0);
                n.fpu_d(50, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BDE0; return;
                } else {
                    cur_pc = 0x8028BDD4;
                }
            }
            0x8028BDD4 => {
                cyc += 3;
                n.fpu_mtc1(0, 0u32);
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BE60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028BDE0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028bde0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028BDE0 => {
                cyc += 7;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x24));
                n.fpu_s(2, 6, 4, 4);
                n.fpu_s(2, 10, 8, 8);
                n.r[31] = 0xFFFFFFFF8028BDFCu64;
                n.fpu_s(0, 12, 6, 10);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x8028BDFC => {
                cyc += 12;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x20));
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_s(3, 18, 16, 0);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 4, 18, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_d(2, 6, 4, 8);
                n.fpu_d(13, 10, 6, 0);
                n.r[4] = n.fpu_mfc1(10);
                n.r[31] = 0xFFFFFFFF8028BE2Cu64;
                n.cycles = cyc; n.pc = 0x802AD7D4; return;
            }
            0x8028BE2C => {
                cyc += 14;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[2] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[15] as u32);
                n.fpu_mtc1(8, 0u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_w(32, 18, 16);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3330));
                n.fpu_s(33, 4, 18, 0);
                n.fpu_d(3, 6, 4, 8);
                n.fpu_d(2, 16, 6, 10);
                n.fpu_d(32, 0, 16, 0);
                cur_pc = 0x8028BE60;
            }
            0x8028BE60 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028BE70 => {
                cyc += 7;
                n.r[14] = n.r16(n.r[4] as u32) as u64;
                n.r[5] = ((n.r[5] as u32) << 24) as i32 as i64 as u64;
                n.r[6] = ((n.r[6] as u32) << 24) as i32 as i64 as u64;
                n.r[15] = n.r[14] & 0x200u64;
                n.r[6] = ((n.r[6] as i32) >> 24) as i64 as u64;
                let b_taken = n.r[15] != 0u64;
                n.r[5] = ((n.r[5] as i32) >> 24) as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BEA4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028BE8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028be8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028BE8C => {
                cyc += 3;
                n.r[1] = if (n.r[5] as i64) < (-50i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028BEA4;
                } else {
                    cur_pc = 0x8028BE98;
                }
            }
            0x8028BE98 => {
                cyc += 4;
                n.r[24] = n.r16(n.r[4] as u32) as u64;
                n.r[25] = n.r[24] | 0x200u64;
                n.w16(n.r[4] as u32, n.r[25] as u16);
                cur_pc = 0x8028BEA4;
            }
            0x8028BEA4 => {
                cyc += 4;
                n.r[8] = n.r16(n.r[4] as u32) as u64;
                n.r[9] = n.r[8] & 0x100u64;
                let b_taken = n.r[9] != 0u64;
                n.r[1] = if (n.r[5] as i64) < (51i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8028BEC8;
                } else {
                    cur_pc = 0x8028BEB4;
                }
            }
            0x8028BEB4 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8028BEC8;
                } else {
                    cur_pc = 0x8028BEBC;
                }
            }
            0x8028BEBC => {
                cyc += 4;
                n.r[10] = n.r16(n.r[4] as u32) as u64;
                n.r[11] = n.r[10] | 0x100u64;
                n.w16(n.r[4] as u32, n.r[11] as u16);
                cur_pc = 0x8028BEC8;
            }
            0x8028BEC8 => {
                cyc += 4;
                n.r[12] = n.r16(n.r[4] as u32) as u64;
                n.r[13] = n.r[12] & 0x8000u64;
                let b_taken = n.r[13] != 0u64;
                n.r[1] = if (n.r[6] as i64) < (-50i64) { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x8028BEEC;
                } else {
                    cur_pc = 0x8028BED8;
                }
            }
            0x8028BED8 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8028BEEC;
                } else {
                    cur_pc = 0x8028BEE0;
                }
            }
            0x8028BEE0 => {
                cyc += 4;
                n.r[14] = n.r16(n.r[4] as u32) as u64;
                n.r[15] = n.r[14] | 0x8000u64;
                n.w16(n.r[4] as u32, n.r[15] as u16);
                cur_pc = 0x8028BEEC;
            }
            0x8028BEEC => {
                cyc += 4;
                n.r[24] = n.r16(n.r[4] as u32) as u64;
                n.r[25] = n.r[24] & 0x4000u64;
                let b_taken = n.r[25] != 0u64;
                n.r[1] = if (n.r[6] as i64) < (51i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BF10; return;
                } else {
                    cur_pc = 0x8028BEFC;
                }
            }
            0x8028BEFC => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028BF10; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028BF04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028bf04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028BF04 => {
                cyc += 4;
                n.r[8] = n.r16(n.r[4] as u32) as u64;
                n.r[9] = n.r[8] | 0x4000u64;
                n.w16(n.r[4] as u32, n.r[9] as u16);
                cur_pc = 0x8028BF10;
            }
            0x8028BF10 => {
                cyc += 4;
                n.r[10] = n.r16(n.r[4] as u32) as u64;
                n.r[11] = n.r[10] & 0x2000u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    cur_pc = 0x8028BF2C;
                } else {
                    cur_pc = 0x8028BF20;
                }
            }
            0x8028BF20 => {
                cyc += 4;
                n.r[12] = n.r16(n.r[4] as u32) as u64;
                n.r[13] = n.r[12] | 0x30u64;
                n.w16(n.r[4] as u32, n.r[13] as u16);
                cur_pc = 0x8028BF2C;
            }
            0x8028BF2C => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8028BF34 => {
                cyc += 13;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[7] as u32);
                n.r[7] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as i8 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.r[6] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as i8 as i64 as u64;
                n.r[5] = 0u64;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF8028BF68u64;
                n.r[7] = (0u32.wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8028BBF4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8028bf68(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8028BF68 => {
                cyc += 28;
                n.r[1] = 0x40F00000u64;
                n.fpu_mtc1(7, n.r[1] as u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_s(33, 4, 0, 0);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_d(2, 8, 4, 6);
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3328));
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x37)) as i8 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0x3B)) as i8 as i64 as u64;
                n.r[1] = 0x40E00000u64;
                n.multu(n.r[24] as u32, n.r[24] as u32);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_d(3, 16, 8, 10);
                n.r[25] = n.lo;
                n.multu(n.r[8] as u32, n.r[8] as u32);
                n.r[9] = n.lo;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_mtc1(8, n.r[10] as u32);
                n.fpu_w(32, 12, 8);
                n.fpu_d(0, 4, 16, 18);
                n.fpu_d(13, 6, 4, 0);
                n.r[15] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF8028BFD8u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2E), n.r[15] as u16);
                n.cycles = cyc; n.pc = 0x802D5FE0; return;
            }
            0x8028BFD8 => {
                cyc += 17;
                n.fpu_s(13, 10, 0, 0);
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_add(0xC70)) as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x28), 0u64 as u16);
                n.r[12] = n.fpu_mfc1(10);
                n.r[14] = (0u32.wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u16);
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x2C)) as i16 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x7FF0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as i32) >> 16) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2A), n.r[24] as u16);
                n.r[9] = ((n.r[25] as u32).wrapping_add(0xFFFFE000)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (16i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w16((n.r[29] as u32).wrapping_add(0x2A), n.r[9] as u16);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8028C04C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8028C01C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

