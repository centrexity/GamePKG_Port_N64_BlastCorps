// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x8027AFBC {
            if v_pc < 0x8027A7E0 {
                if v_pc < 0x8027A3B8 {
                    if v_pc < 0x8027A1C0 {
                        if v_pc >= 0x8027A028 && v_pc <= 0x8027A028 { f_8027a028(n); }
                        else                         if v_pc >= 0x8027A0A8 && v_pc <= 0x8027A0A8 { f_8027a0a8(n); }
                        else                         if v_pc >= 0x8027A128 && v_pc <= 0x8027A1AC { f_8027a128(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027A1C0 && v_pc <= 0x8027A204 { f_8027a1c0(n); }
                        else                         if v_pc >= 0x8027A214 && v_pc <= 0x8027A214 { f_8027a214(n); }
                        else                         if v_pc >= 0x8027A294 && v_pc <= 0x8027A31C { f_8027a294(n); }
                        else                         if v_pc >= 0x8027A330 && v_pc <= 0x8027A3A0 { f_8027a330(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027A5DC {
                        if v_pc >= 0x8027A3B8 && v_pc <= 0x8027A444 { f_8027a3b8(n); }
                        else                         if v_pc >= 0x8027A44C && v_pc <= 0x8027A4D4 { f_8027a44c(n); }
                        else                         if v_pc >= 0x8027A4E4 && v_pc <= 0x8027A504 { f_8027a4e4(n); }
                        else                         if v_pc >= 0x8027A534 && v_pc <= 0x8027A5B4 { f_8027a534(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027A5DC && v_pc <= 0x8027A62C { f_8027a5dc(n); }
                        else                         if v_pc >= 0x8027A654 && v_pc <= 0x8027A6C0 { f_8027a654(n); }
                        else                         if v_pc >= 0x8027A6E8 && v_pc <= 0x8027A6E8 { f_8027a6e8(n); }
                        else                         if v_pc >= 0x8027A750 && v_pc <= 0x8027A7DC { f_8027a750(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8027ABEC {
                    if v_pc < 0x8027AA04 {
                        if v_pc >= 0x8027A7E0 && v_pc <= 0x8027A85C { f_8027a7e0(n); }
                        else                         if v_pc >= 0x8027A860 && v_pc <= 0x8027A8DC { f_8027a860(n); }
                        else                         if v_pc >= 0x8027A8E0 && v_pc <= 0x8027A95C { f_8027a8e0(n); }
                        else                         if v_pc >= 0x8027A960 && v_pc <= 0x8027A9E0 { f_8027a960(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027AA04 && v_pc <= 0x8027AA18 { f_8027aa04(n); }
                        else                         if v_pc >= 0x8027AA94 && v_pc <= 0x8027AAB4 { f_8027aa94(n); }
                        else                         if v_pc >= 0x8027AAB8 && v_pc <= 0x8027AB44 { f_8027aab8(n); }
                        else                         if v_pc >= 0x8027AB50 && v_pc <= 0x8027ABE0 { f_8027ab50(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027ADF0 {
                        if v_pc >= 0x8027ABEC && v_pc <= 0x8027AC5C { f_8027abec(n); }
                        else                         if v_pc >= 0x8027AC8C && v_pc <= 0x8027AD14 { f_8027ac8c(n); }
                        else                         if v_pc >= 0x8027AD1C && v_pc <= 0x8027AD68 { f_8027ad1c(n); }
                        else                         if v_pc >= 0x8027AD70 && v_pc <= 0x8027AD70 { f_8027ad70(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027ADF0 && v_pc <= 0x8027AE3C { f_8027adf0(n); }
                        else                         if v_pc >= 0x8027AE4C && v_pc <= 0x8027AE4C { f_8027ae4c(n); }
                        else                         if v_pc >= 0x8027AECC && v_pc <= 0x8027AF54 { f_8027aecc(n); }
                        else                         if v_pc >= 0x8027AF68 && v_pc <= 0x8027AFB4 { f_8027af68(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x8027B740 {
                if v_pc < 0x8027B334 {
                    if v_pc < 0x8027B124 {
                        if v_pc >= 0x8027AFBC && v_pc <= 0x8027AFBC { f_8027afbc(n); }
                        else                         if v_pc >= 0x8027B03C && v_pc <= 0x8027B094 { f_8027b03c(n); }
                        else                         if v_pc >= 0x8027B0A4 && v_pc <= 0x8027B0A4 { f_8027b0a4(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027B124 && v_pc <= 0x8027B1A4 { f_8027b124(n); }
                        else                         if v_pc >= 0x8027B1C4 && v_pc <= 0x8027B1F0 { f_8027b1c4(n); }
                        else                         if v_pc >= 0x8027B200 && v_pc <= 0x8027B280 { f_8027b200(n); }
                        else                         if v_pc >= 0x8027B2A4 && v_pc <= 0x8027B328 { f_8027b2a4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027B504 {
                        if v_pc >= 0x8027B334 && v_pc <= 0x8027B3AC { f_8027b334(n); }
                        else                         if v_pc >= 0x8027B3B4 && v_pc <= 0x8027B3B4 { f_8027b3b4(n); }
                        else                         if v_pc >= 0x8027B434 && v_pc <= 0x8027B474 { f_8027b434(n); }
                        else                         if v_pc >= 0x8027B484 && v_pc <= 0x8027B484 { f_8027b484(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027B504 && v_pc <= 0x8027B5A0 { f_8027b504(n); }
                        else                         if v_pc >= 0x8027B5A8 && v_pc <= 0x8027B620 { f_8027b5a8(n); }
                        else                         if v_pc >= 0x8027B62C && v_pc <= 0x8027B6D0 { f_8027b62c(n); }
                        else                         if v_pc >= 0x8027B6D8 && v_pc <= 0x8027B6DC { f_8027b6d8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x8027BBD8 {
                    if v_pc < 0x8027B9A8 {
                        if v_pc >= 0x8027B740 && v_pc <= 0x8027B7C0 { f_8027b740(n); }
                        else                         if v_pc >= 0x8027B7D8 && v_pc <= 0x8027B870 { f_8027b7d8(n); }
                        else                         if v_pc >= 0x8027B874 && v_pc <= 0x8027B8FC { f_8027b874(n); }
                        else                         if v_pc >= 0x8027B910 && v_pc <= 0x8027B9A0 { f_8027b910(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027B9A8 && v_pc <= 0x8027BA30 { f_8027b9a8(n); }
                        else                         if v_pc >= 0x8027BA38 && v_pc <= 0x8027BACC { f_8027ba38(n); }
                        else                         if v_pc >= 0x8027BAD8 && v_pc <= 0x8027BB54 { f_8027bad8(n); }
                        else                         if v_pc >= 0x8027BB58 && v_pc <= 0x8027BBD4 { f_8027bb58(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x8027BE4C {
                        if v_pc >= 0x8027BBD8 && v_pc <= 0x8027BC64 { f_8027bbd8(n); }
                        else                         if v_pc >= 0x8027BC68 && v_pc <= 0x8027BCF0 { f_8027bc68(n); }
                        else                         if v_pc >= 0x8027BD0C && v_pc <= 0x8027BD80 { f_8027bd0c(n); }
                        else                         if v_pc >= 0x8027BDB0 && v_pc <= 0x8027BE3C { f_8027bdb0(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x8027BE4C && v_pc <= 0x8027BEBC { f_8027be4c(n); }
                        else                         if v_pc >= 0x8027BEC4 && v_pc <= 0x8027BF14 { f_8027bec4(n); }
                        else                         if v_pc >= 0x8027BF5C && v_pc <= 0x8027BF5C { f_8027bf5c(n); }
                        else                         if v_pc >= 0x8027BFA4 && v_pc <= 0x8027BFA4 { f_8027bfa4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x8027A028 || nxt > 0x8027BFA4 { return; }
    }
}

pub fn f_8027a028(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A028 => {
                cyc += 33;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFB7000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x78), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[11] = 0x204u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFBA000000u64;
                n.r[15] = n.r[15] | 0x1402u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFB9000000u64;
                n.r[10] = n.r[10] | 0x31Du64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = 0x500000u64;
                n.r[12] = n.r[12] | 0x4240u64;
                n.w32((n.r[29] as u32).wrapping_add(0x70), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027A0A8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a0a8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A0A8 => {
                cyc += 33;
                n.r[24] = 0xFFFFFFFFFC110000u64;
                n.r[24] = n.r[24] | 0x9623u64;
                n.w32((n.r[25] as u32).wrapping_add(0x4), 0u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x6C), n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[9] as u32);
                n.w32(n.r[11] as u32, n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x6C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFFF2F0000u64;
                n.r[8] = n.r[8] | 0xFFFFu64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.r[12] = n.r[12] | 0xC02u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[14] = 0x2000u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFFBB000000u64;
                n.r[8] = n.r[8] | 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x8027A128; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a128(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A128 => {
                cyc += 26;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[14] = 0x1Eu64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[8] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[12] as u32).wrapping_sub(0x2E84)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_sub(0x2E80)) as i32 as i64 as u64;
                n.r[10] = 0x28u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                n.div(n.r[14] as i32, n.r[13] as i32);
                n.r[15] = n.lo;
                n.r[8] = n.r[15] & 0xFFu64;
                n.r[25] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.multu(n.r[8] as u32, n.r[25] as u32);
                n.w8((n.r[29] as u32).wrapping_add(0xBA), n.r[15] as u8);
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8027A194;
                } else {
                    cur_pc = 0x8027A190;
                }
            }
            0x8027A190 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027A190); return;
            }
            0x8027A194 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[13] != n.r[1];
                n.r[1] = 0xFFFFFFFF80000000u64;
                if b_taken {
                    cur_pc = 0x8027A1AC;
                } else {
                    cur_pc = 0x8027A1A0;
                }
            }
            0x8027A1A0 => {
                cyc += 2;
                let b_taken = n.r[14] != n.r[1];
                if b_taken {
                    cur_pc = 0x8027A1AC;
                } else {
                    cur_pc = 0x8027A1A8;
                }
            }
            0x8027A1A8 => {
                cyc += 1;
                n.cycles = cyc; n.on_break(0x8027A1A8); return;
            }
            0x8027A1AC => {
                cyc += 5;
                n.r[9] = n.lo;
                n.r[11] = ((n.r[10] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0xBB), n.r[11] as u8);
                let b_taken = (n.r[24] as i64) <= 0;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027A750; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027A1C0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a1c0(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A1C0 => {
                cyc += 17;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFFA000000u64;
                n.r[1] = 0xFFFFFFFFFFFFFF00u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[13] as u32);
                n.w32(n.r[15] as u32, n.r[12] as u32);
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[25] = n.r[8] & 0xFFu64;
                n.r[10] = n.r[25] | n.r[1];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027A204u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802796D8; return;
            }
            0x8027A204 => {
                cyc += 4;
                n.w8((n.r[29] as u32).wrapping_add(0x14B), n.r[2] as u8);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x14B)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027A750; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027A214; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a214(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A214 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xB0)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFFCB60)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[25] as u32).wrapping_add(0xC));
                n.fpu_lwc1(6, (n.r[12] as u32).wrapping_add(0xC));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xA8));
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.fpu_s(1, 10, 6, 8);
                n.fpu_s(2, 18, 10, 16);
                n.fpu_s(0, 4, 8, 18);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0xA4));
                n.fpu_lwc1(10, (n.r[25] as u32).wrapping_add(0x10));
                n.fpu_lwc1(6, (n.r[12] as u32).wrapping_add(0x10));
                n.fpu_lwc1(4, (n.r[25] as u32).wrapping_add(0x10));
                n.fpu_s(1, 8, 6, 10);
                n.fpu_s(2, 18, 8, 16);
                n.fpu_s(0, 6, 4, 18);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xA0));
                n.fpu_lwc1(8, (n.r[25] as u32).wrapping_add(0x14));
                n.fpu_lwc1(10, (n.r[12] as u32).wrapping_add(0x14));
                n.fpu_lwc1(6, (n.r[25] as u32).wrapping_add(0x14));
                n.fpu_s(1, 4, 10, 8);
                n.fpu_s(2, 18, 4, 16);
                n.cycles = cyc; n.pc = 0x8027A294; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a294(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A294 => {
                cyc += 33;
                n.fpu_s(0, 10, 6, 18);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x9C));
                n.fpu_lwc1(4, n.r[25] as u32);
                n.fpu_lwc1(8, n.r[12] as u32);
                n.fpu_lwc1(10, n.r[25] as u32);
                n.fpu_s(1, 6, 8, 4);
                n.fpu_s(2, 18, 6, 16);
                n.fpu_s(0, 8, 10, 18);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_lwc1(6, (n.r[25] as u32).wrapping_add(0x4));
                n.fpu_lwc1(4, (n.r[12] as u32).wrapping_add(0x4));
                n.fpu_lwc1(8, (n.r[25] as u32).wrapping_add(0x4));
                n.fpu_s(1, 10, 4, 6);
                n.fpu_s(2, 18, 10, 16);
                n.fpu_s(0, 4, 8, 18);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x94));
                n.fpu_lwc1(10, (n.r[25] as u32).wrapping_add(0x8));
                n.fpu_lwc1(6, (n.r[12] as u32).wrapping_add(0x8));
                n.fpu_lwc1(4, (n.r[25] as u32).wrapping_add(0x8));
                n.fpu_s(1, 8, 6, 10);
                n.fpu_lwc1(10, (n.r[1] as u32).wrapping_sub(0x2E7C));
                n.r[1] = 0x3FF00000u64;
                n.fpu_s(2, 18, 8, 16);
                n.fpu_s(0, 8, 16, 10);
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0xA8));
                n.fpu_s(0, 6, 4, 18);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x90));
                n.fpu_d(62, 0, 18, 4);
                cur_pc = 0x8027A314;
            }
            0x8027A314 => {
                cyc += 2;
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027A330; return;
                } else {
                    cur_pc = 0x8027A31C;
                }
            }
            0x8027A31C => {
                cyc += 6;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xB4)) as i32 as i64 as u64;
                n.fpu_mtc1(6, 0u32);
                n.r[9] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xB4), n.r[9] as u32);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xA8));
                n.cycles = cyc; n.pc = 0x8027A330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a330(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A330 => {
                cyc += 11;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x98));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0xA4));
                n.fpu_mtc1(19, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(1, 8, 16, 10);
                n.fpu_s(33, 4, 8, 0);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x8C));
                n.fpu_d(60, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027A374;
                } else {
                    cur_pc = 0x8027A35C;
                }
            }
            0x8027A35C => {
                cyc += 7;
                n.fpu_mtc1(7, 0u32);
                n.fpu_mtc1(6, 0u32);
                n.fpu_d(1, 16, 6, 4);
                n.fpu_d(32, 10, 16, 0);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x8C));
                cur_pc = 0x8027A374;
            }
            0x8027A374 => {
                cyc += 11;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x90));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x9C));
                n.fpu_mtc1(17, 0u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(1, 6, 8, 18);
                n.fpu_s(33, 4, 6, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x88));
                n.fpu_d(60, 0, 4, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027A3B8; return;
                } else {
                    cur_pc = 0x8027A3A0;
                }
            }
            0x8027A3A0 => {
                cyc += 7;
                n.fpu_mtc1(11, 0u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_d(1, 8, 10, 4);
                n.fpu_d(32, 18, 8, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x88));
                n.cycles = cyc; n.pc = 0x8027A3B8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a3b8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A3B8 => {
                cyc += 9;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x8C));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 16, 6, 0);
                n.fpu_d(60, 0, 10, 16);
                let b_taken = n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027A3FC;
                } else {
                    cur_pc = 0x8027A3DC;
                }
            }
            0x8027A3DC => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x88));
                n.r[1] = 0x3FE00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 8, 4, 0);
                n.fpu_d(60, 0, 18, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0x3F800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027A44C; return;
                } else {
                    cur_pc = 0x8027A400;
                }
            }
            0x8027A3FC => {
                cyc += 2;
                n.r[1] = 0x3F800000u64;
                cur_pc = 0x8027A400;
            }
            0x8027A400 => {
                cyc += 17;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0xA4));
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0xA0));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x9C));
                n.fpu_mtc1(4, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x98)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x90)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                n.r[31] = 0xFFFFFFFF8027A444u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x802D5FF0; return;
            }
            0x8027A444 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027A4C8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027A44C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a44c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A44C => {
                cyc += 31;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x98));
                n.r[1] = 0x40000000u64;
                n.fpu_mtc1(11, n.r[1] as u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(33, 16, 6, 0);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x90));
                n.fpu_d(0, 4, 16, 10);
                n.fpu_mtc1(16, 0u32);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_s(33, 6, 18, 0);
                n.fpu_d(32, 8, 4, 0);
                n.r[1] = 0x3F800000u64;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0xA0));
                n.fpu_d(0, 10, 6, 16);
                n.r[5] = n.fpu_mfc1(8);
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xA4));
                n.fpu_mtc1(16, 0u32);
                n.fpu_d(32, 4, 10, 0);
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x9C));
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[7] = n.fpu_mfc1(4);
                n.fpu_mtc1(4, 0u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x14));
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.r[31] = 0xFFFFFFFF8027A4C8u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x24));
                n.cycles = cyc; n.pc = 0x802D5FF0; return;
            }
            0x8027A4C8 => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027A4D4u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027B87C; return;
            }
            0x8027A4D4 => {
                cyc += 4;
                n.w8((n.r[29] as u32).wrapping_add(0x14B), n.r[2] as u8);
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x14B)) as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027A504; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027A4E4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a4e4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A4E4 => {
                cyc += 8;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0xFFFFC680)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC678)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC64C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027A504u64;
                n.r[7] = 0x223u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x8027A504 => {
                cyc += 12;
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x15B)) as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[14] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 7) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32) << 6) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFCC70)) as i32 as i64 as u64;
                n.r[5] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027A534u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xC0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D5810; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a534(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A534 => {
                cyc += 33;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[9] = 0x1040000u64;
                n.r[9] = n.r[9] | 0x40u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[10] as u32);
                n.w32(n.r[11] as u32, n.r[9] as u32);
                n.r[24] = n.r8((n.r[29] as u32).wrapping_add(0x15B)) as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 7) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32) << 6) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFCC70)) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = n.r[25] & n.r[1];
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[14] = 0x4F00000u64;
                n.r[14] = n.r[14] | 0x100u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                cur_pc = 0x8027A5B4;
            }
            0x8027A5B4 => {
                cyc += 10;
                n.r[8] = 0xFFFFFFFF80300000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[13] = n.r[8] & n.r[1];
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x140), 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x144), 0u32);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF8027A5DCu64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x8027A7DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a5dc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A5DC => {
                cyc += 10;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(0xE10)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[10] as u32);
                n.r[6] = n.r[11];
                n.r[31] = 0xFFFFFFFF8027A604u64;
                n.r[5] = n.r[10];
                n.cycles = cyc; n.pc = 0x8027A7DC; return;
            }
            0x8027A604 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0xE10)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[14] as u32);
                n.r[6] = n.r[8];
                n.r[31] = 0xFFFFFFFF8027A62Cu64;
                n.r[5] = n.r[14];
                n.cycles = cyc; n.pc = 0x8027A7DC; return;
            }
            0x8027A62C => {
                cyc += 10;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(0xE10)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[12] as u32);
                n.r[6] = n.r[9];
                n.r[31] = 0xFFFFFFFF8027A654u64;
                n.r[5] = n.r[12];
                n.cycles = cyc; n.pc = 0x8027A7DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a654(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A654 => {
                cyc += 27;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x50), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = 0x4700000u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0xE10)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[8] as u32);
                n.r[13] = n.r[13] | 0x80u64;
                n.r[12] = 0xFFFFFFFF80300000u64;
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0xFFFFBEE0)) as i32 as i64 as u64;
                n.r[1] = 0x1FFF0000u64;
                n.r[1] = n.r[1] | 0xFFFFu64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x100)) as i32 as i64 as u64;
                n.r[10] = n.r[9] & n.r[1];
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x140), 0u32);
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027A6C0u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x8027A7DC; return;
            }
            0x8027A6C0 => {
                cyc += 10;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(0xE10)) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[15] as u32);
                n.r[6] = n.r[8];
                n.r[31] = 0xFFFFFFFF8027A6E8u64;
                n.r[5] = n.r[15];
                n.cycles = cyc; n.pc = 0x8027A7DC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a6e8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A6E8 => {
                cyc += 26;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x144)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x140)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4C), n.r[10] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0xE10)) as i32 as i64 as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x140), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x144), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[11] as u32);
                n.r[24] = 0xFFFFFFFFBD000000u64;
                n.w32(n.r[14] as u32, n.r[24] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.w32((n.r[15] as u32).wrapping_add(0x4), 0u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xBC)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x2E80)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[29] as u32).wrapping_add(0xBB)) as u64;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0xBA)) as u64;
                n.r[9] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                n.r[25] = ((n.r[8] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0xBC), n.r[9] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0xBB), n.r[25] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027A1C0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027A750; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a750(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A750 => {
                cyc += 31;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.r[14] = 0xFFFFFFFFE7000000u64;
                n.r[12] = 0xFFFFFFFFBA000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x48), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.r[12] = n.r[12] | 0x602u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[25] as u32);
                n.w32(n.r[9] as u32, n.r[12] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), 0u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[11] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14C), n.r[24] as u32);
                n.w32(n.r[15] as u32, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), 0u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14C)) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[13] as u32);
                cur_pc = 0x8027A7C8;
            }
            0x8027A7C8 => {
                cyc += 3;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                cur_pc = 0x8027A7D0;
            }
            0x8027A7D0 => {
                cyc += 3;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x150)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027A7DC => {
                cyc += 2;
                n.r[14] = n.r32(n.r[4] as u32) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027A7E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a7e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A7E0 => {
                cyc += 32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD0)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFFD100000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[1] = 0xFFFFFFFF80000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x2E90)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFFF5100000u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.w32((n.r[12] as u32).wrapping_add(0x4), n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[25] = 0x7080000u64;
                n.r[25] = n.r[25] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x20), n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[14] as u32);
                n.w32(n.r[24] as u32, n.r[15] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x20)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFFE6000000u64;
                n.r[24] = 0xFFFFFFFFF3000000u64;
                n.w32((n.r[8] as u32).wrapping_add(0x4), n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[8] = 0x7700000u64;
                cur_pc = 0x8027A85C;
            }
            0x8027A85C => {
                cyc += 2;
                n.r[8] = n.r[8] | 0x7045u64;
                n.cycles = cyc; n.pc = 0x8027A860; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a860(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A860 => {
                cyc += 32;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[10] as u32);
                n.w32(n.r[12] as u32, n.r[11] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFFE7000000u64;
                n.w32((n.r[13] as u32).wrapping_add(0x4), 0u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                n.w32(n.r[25] as u32, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFFF5100000u64;
                n.r[25] = n.r[25] | 0x3C00u64;
                n.w32((n.r[9] as u32).wrapping_add(0x4), n.r[8] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = 0x80000u64;
                n.r[9] = n.r[9] | 0x200u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[11] as u32);
                n.w32(n.r[13] as u32, n.r[12] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFF2000000u64;
                n.w32((n.r[14] as u32).wrapping_add(0x4), 0u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                cur_pc = 0x8027A8DC;
            }
            0x8027A8DC => {
                cyc += 2;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027A8E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a8e0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A8E0 => {
                cyc += 32;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.w32(n.r[8] as u32, n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[15] = 0x1D0000u64;
                n.r[15] = n.r[15] | 0xC038u64;
                n.w32((n.r[10] as u32).wrapping_add(0x4), n.r[9] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[11] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[12] as u32);
                n.w32(n.r[14] as u32, n.r[13] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w32((n.r[24] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[25] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.w32(n.r[10] as u32, n.r[9] as u32);
                n.r[9] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 1) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0xA)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                cur_pc = 0x8027A95C;
            }
            0x8027A95C => {
                cyc += 2;
                n.r[12] = n.r[11] & 0xFFu64;
                n.cycles = cyc; n.pc = 0x8027A960; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027a960(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027A960 => {
                cyc += 32;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[24] = n.r[15] & 0xFFu64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 16) as i32 as i64 as u64;
                n.r[8] = n.r[13] | n.r[25];
                n.r[11] = n.r[10] & 0xFFu64;
                n.r[12] = n.r[8] | n.r[11];
                n.w32((n.r[14] as u32).wrapping_add(0x4), n.r[12] as u32);
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFFBF000000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x4), n.r[15] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[24] as u32);
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.w32(n.r[25] as u32, n.r[13] as u32);
                n.r[13] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 1) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 1) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 1) as i32 as i64 as u64;
                n.r[10] = n.r[9] & 0xFFu64;
                n.r[14] = n.r[12] & 0xFFu64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                cur_pc = 0x8027A9DC;
            }
            0x8027A9DC => {
                cyc += 2;
                n.r[8] = ((n.r[10] as u32) << 16) as i32 as i64 as u64;
                cur_pc = 0x8027A9E0;
            }
            0x8027A9E0 => {
                cyc += 9;
                n.r[25] = ((n.r[13] as u32).wrapping_add(0x1E)) as i32 as i64 as u64;
                n.r[9] = n.r[25] & 0xFFu64;
                n.r[24] = n.r[8] | n.r[15];
                n.r[10] = n.r[24] | n.r[9];
                n.w32((n.r[11] as u32).wrapping_add(0x4), n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.w32(n.r[4] as u32, n.r[12] as u32);
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027aa04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AA04 => {
                cyc += 2;
                let b_taken = n.r[5] == 0u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AB50; return;
                } else {
                    cur_pc = 0x8027AA0C;
                }
            }
            0x8027AA08 => {
                cyc += 2;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF0)) as i32 as i64 as u64;
                cur_pc = 0x8027AA0C;
            }
            0x8027AA0C => {
                cyc += 2;
                let b_taken = n.r[6] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AAB4; return;
                } else {
                    cur_pc = 0x8027AA14;
                }
            }
            0x8027AA14 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xC), 0u32);
                cur_pc = 0x8027AA18;
            }
            0x8027AA18 => {
                cyc += 32;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.fpu_lwc1(4, n.r[8] as u32);
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_lwc1(6, n.r[11] as u32);
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(6, n.r[14] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[24] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x4));
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(8, n.r[10] as u32);
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027AA94; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027aa94(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AA94 => {
                cyc += 2;
                n.r[12] = ((n.r[11] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x8027AA98;
            }
            0x8027AA98 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AA18; return;
                } else {
                    cur_pc = 0x8027AAA4;
                }
            }
            0x8027AAA4 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[6] as u32);
                n.r[6] = n.r[5];
                let b_taken = 0u64 == 0u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AB50; return;
                } else {
                    cur_pc = 0x8027AAB4;
                }
            }
            0x8027AAB4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xC), 0u32);
                n.cycles = cyc; n.pc = 0x8027AAB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027aab8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AAB8 => {
                cyc += 32;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.fpu_lwc1(10, n.r[8] as u32);
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_lwc1(16, n.r[10] as u32);
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(16, n.r[13] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[5] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[5] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4));
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(18, n.r[9] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x8027AB34;
            }
            0x8027AB34 => {
                cyc += 2;
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x8027AB38;
            }
            0x8027AB38 => {
                cyc += 3;
                n.r[1] = if (n.r[11] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027AAB8; return; }
                    cur_pc = 0x8027AAB8;
                } else {
                    cur_pc = 0x8027AB44;
                }
            }
            0x8027AB44 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[7] as u32);
                n.r[7] = n.r[5];
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027AB50; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ab50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AB50 => {
                cyc += 3;
                n.r[1] = 0x1u64;
                let b_taken = n.r[6] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027ABF8; return;
                } else {
                    cur_pc = 0x8027AB5C;
                }
            }
            0x8027AB5C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xC), 0u32);
                cur_pc = 0x8027AB60;
            }
            0x8027AB60 => {
                cyc += 32;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[12] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.fpu_lwc1(4, n.r[8] as u32);
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[7] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[7] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x4));
                n.fpu_lwc1(6, n.r[9] as u32);
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[4] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(6, n.r[12] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[6] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[6] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x4));
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(8, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xC)) as i32 as i64 as u64;
                cur_pc = 0x8027ABDC;
            }
            0x8027ABDC => {
                cyc += 2;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x8027ABE0;
            }
            0x8027ABE0 => {
                cyc += 3;
                n.r[1] = if (n.r[10] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xC), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027AB60; return; }
                    cur_pc = 0x8027AB60;
                } else {
                    n.cycles = cyc; n.pc = 0x8027ABEC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027abec(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027ABEC => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x8), n.r[7] as u32);
                n.r[7] = n.r[6];
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                cur_pc = 0x8027ABF8;
            }
            0x8027ABF8 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027AC00 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                let b_taken = n.r[14] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                if b_taken {
                    cur_pc = 0x8027AC30;
                } else {
                    cur_pc = 0x8027AC1C;
                }
            }
            0x8027AC1C => {
                cyc += 5;
                n.r[15] = 0x1u64;
                n.r[24] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[15] as u32);
                if b_taken {
                    cur_pc = 0x8027AC5C;
                } else {
                    cur_pc = 0x8027AC30;
                }
            }
            0x8027AC30 => {
                cyc += 4;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    cur_pc = 0x8027AC50;
                } else {
                    cur_pc = 0x8027AC40;
                }
            }
            0x8027AC40 => {
                cyc += 4;
                n.r[8] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[8] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                if b_taken {
                    cur_pc = 0x8027AC5C;
                } else {
                    cur_pc = 0x8027AC50;
                }
            }
            0x8027AC50 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), 0u32);
                cur_pc = 0x8027AC5C;
            }
            0x8027AC5C => {
                cyc += 12;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_mtc1(6, 0u32);
                n.r[12] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[13] as u32).wrapping_add(0x4));
                n.fpu_s(60, 0, 4, 6);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x1C));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AC94; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027AC8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ac8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AC8C => {
                cyc += 3;
                n.fpu_s(7, 8, 4, 0);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x1C));
                cur_pc = 0x8027AC94;
            }
            0x8027AC94 => {
                cyc += 12;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_mtc1(16, 0u32);
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[25] as u32).wrapping_add(0x4));
                n.fpu_s(60, 0, 10, 16);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x18));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027ACCC;
                } else {
                    cur_pc = 0x8027ACC4;
                }
            }
            0x8027ACC4 => {
                cyc += 3;
                n.fpu_s(7, 18, 10, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x18));
                cur_pc = 0x8027ACCC;
            }
            0x8027ACCC => {
                cyc += 6;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x1C));
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_s(60, 0, 4, 6);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027ACF0;
                } else {
                    cur_pc = 0x8027ACE4;
                }
            }
            0x8027ACE4 => {
                cyc += 3;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[8] as u32);
                if b_taken {
                    cur_pc = 0x8027ACF8;
                } else {
                    cur_pc = 0x8027ACF0;
                }
            }
            0x8027ACF0 => {
                cyc += 3;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[9] as u32);
                cur_pc = 0x8027ACF8;
            }
            0x8027ACF8 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[11] != n.r[10];
                if b_taken {
                    cur_pc = 0x8027AD14;
                } else {
                    cur_pc = 0x8027AD08;
                }
            }
            0x8027AD08 => {
                cyc += 3;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AD1C; return;
                } else {
                    cur_pc = 0x8027AD14;
                }
            }
            0x8027AD14 => {
                cyc += 3;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x8027AD1C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ad1c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AD1C => {
                cyc += 14;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[24] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[25] as u32).wrapping_add(0x4));
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3968));
                n.fpu_s(33, 16, 8, 0);
                n.fpu_d(60, 0, 16, 10);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AD70; return;
                } else {
                    cur_pc = 0x8027AD54;
                }
            }
            0x8027AD54 => {
                cyc += 5;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3960));
                n.fpu_d(60, 0, 18, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AD70; return;
                } else {
                    cur_pc = 0x8027AD68;
                }
            }
            0x8027AD68 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B1F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027AD70; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ad70(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AD70 => {
                cyc += 33;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x3FF00000u64;
                n.r[11] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[10] as u32).wrapping_add(0x4));
                n.fpu_mtc1(9, n.r[1] as u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 4, 6, 0);
                n.r[1] = 0x3F800000u64;
                n.fpu_d(3, 10, 8, 4);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_d(32, 16, 10, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(18, (n.r[10] as u32).wrapping_add(0x4));
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x20));
                n.r[14] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[15] as u32).wrapping_add(0x8));
                n.fpu_s(2, 4, 6, 8);
                n.fpu_swc1(4, (n.r[15] as u32).wrapping_add(0x8));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027ADF0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027adf0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027ADF0 => {
                cyc += 20;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(10, n.r[10] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, n.r[25] as u32);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_s(2, 6, 16, 18);
                n.fpu_swc1(6, n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                cur_pc = 0x8027AE3C;
            }
            0x8027AE3C => {
                cyc += 4;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                let b_taken = n.r[8] == n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AF54; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027AE4C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ae4c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AE4C => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[13] as u32).wrapping_add(0x4));
                n.fpu_mtc1(10, 0u32);
                n.fpu_s(7, 4, 8, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(10, (n.r[13] as u32).wrapping_add(0x4));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.r[11] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[8] as u32).wrapping_add(0x8));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 6, 18);
                n.r[15] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[9] as u32).wrapping_add(0x8));
                n.fpu_s(0, 4, 16, 8);
                n.fpu_swc1(4, (n.r[9] as u32).wrapping_add(0x8));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027AECC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027aecc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AECC => {
                cyc += 33;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 10, 6);
                n.r[11] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(18, n.r[9] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, n.r[12] as u32);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 10, 4, 8);
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, n.r[11] as u32);
                cur_pc = 0x8027AF4C;
            }
            0x8027AF4C => {
                cyc += 3;
                n.fpu_s(0, 6, 16, 10);
                n.fpu_swc1(6, n.r[11] as u32);
                cur_pc = 0x8027AF54;
            }
            0x8027AF54 => {
                cyc += 5;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AE3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027AF68; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027af68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AF68 => {
                cyc += 14;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[13] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[15] as u32).wrapping_add(0x8));
                n.fpu_ldc1(8, (n.r[1] as u32).wrapping_sub(0x3958));
                n.fpu_s(33, 4, 18, 0);
                n.fpu_d(60, 0, 4, 8);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AFBC; return;
                } else {
                    cur_pc = 0x8027AFA0;
                }
            }
            0x8027AFA0 => {
                cyc += 5;
                n.fpu_ldc1(16, (n.r[1] as u32).wrapping_sub(0x3950));
                n.fpu_d(60, 0, 16, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027AFBC; return;
                } else {
                    cur_pc = 0x8027AFB4;
                }
            }
            0x8027AFB4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B1F0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027AFBC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027afbc(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027AFBC => {
                cyc += 33;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[1] = 0x3FF00000u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[11] as u32).wrapping_add(0x8));
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 6, 10, 0);
                n.r[1] = 0x3F800000u64;
                n.fpu_d(3, 8, 18, 6);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_d(32, 4, 8, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(16, (n.r[11] as u32).wrapping_add(0x8));
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.r[8] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(10, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027B03C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b03c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B03C => {
                cyc += 23;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[10] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, n.r[14] as u32);
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_s(2, 8, 18, 6);
                n.fpu_swc1(8, n.r[14] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, n.r[24] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_s(2, 10, 4, 16);
                n.fpu_swc1(10, n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x24), 0u32);
                cur_pc = 0x8027B094;
            }
            0x8027B094 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                let b_taken = n.r[11] == n.r[8];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B1C4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027B0A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b0a4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B0A4 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[25] as u32).wrapping_add(0x8));
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(7, 6, 18, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_swc1(8, (n.r[25] as u32).wrapping_add(0x8));
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, n.r[10] as u32);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[15] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 10, 16);
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, n.r[11] as u32);
                n.fpu_s(0, 6, 4, 18);
                n.fpu_swc1(6, n.r[11] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027B124; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b124(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B124 => {
                cyc += 33;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[11] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, n.r[24] as u32);
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x20));
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 4, 16, 10);
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, n.r[25] as u32);
                n.fpu_s(0, 18, 8, 4);
                n.fpu_swc1(18, n.r[25] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[13] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, n.r[25] as u32);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x20));
                n.r[14] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                cur_pc = 0x8027B1A4;
            }
            0x8027B1A4 => {
                cyc += 9;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 10, 16);
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, n.r[11] as u32);
                n.fpu_s(0, 4, 6, 8);
                n.fpu_swc1(4, n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8027B1C4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b1c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B1C4 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[14] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B094; return;
                } else {
                    cur_pc = 0x8027B1D8;
                }
            }
            0x8027B1D8 => {
                cyc += 5;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027B1ECu64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x30)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027AA04; return;
            }
            0x8027B1EC => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x8027B1F0;
            }
            0x8027B1F0 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b200(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B200 => {
                cyc += 33;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFA0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x64), n.r[5] as u32);
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(4, n.r[1] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[4] as u32);
                n.fpu_sdc1(26, (n.r[29] as u32).wrapping_add(0x28));
                n.fpu_sdc1(24, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_sdc1(22, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_sdc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_swc1(4, (n.r[14] as u32).wrapping_add(0x20));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_mtc1(6, 0u32);
                n.fpu_mtc1(10, 0u32);
                n.fpu_lwc1(20, (n.r[15] as u32).wrapping_add(0x20));
                n.fpu_swc1(20, (n.r[15] as u32).wrapping_add(0x10));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_swc1(20, n.r[24] as u32);
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[25] as u32).wrapping_add(0x1C));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_lwc1(26, (n.r[8] as u32).wrapping_add(0x1C));
                n.fpu_swc1(26, (n.r[8] as u32).wrapping_add(0x18));
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_s(6, 24, 26, 0);
                n.fpu_s(6, 22, 24, 0);
                n.fpu_swc1(24, (n.r[9] as u32).wrapping_add(0x14));
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_s(6, 20, 22, 0);
                n.fpu_swc1(22, (n.r[10] as u32).wrapping_add(0xC));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                cur_pc = 0x8027B280;
            }
            0x8027B280 => {
                cyc += 9;
                n.fpu_swc1(20, (n.r[11] as u32).wrapping_add(0x8));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_swc1(20, (n.r[12] as u32).wrapping_add(0x4));
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_lwc1(8, n.r[13] as u32);
                n.fpu_s(60, 0, 8, 10);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x50));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B2AC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027B2A4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b2a4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B2A4 => {
                cyc += 3;
                n.fpu_s(7, 16, 8, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x50));
                cur_pc = 0x8027B2AC;
            }
            0x8027B2AC => {
                cyc += 7;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_mtc1(4, 0u32);
                n.fpu_lwc1(18, (n.r[14] as u32).wrapping_add(0xC));
                n.fpu_s(60, 0, 18, 4);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x4C));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027B2D0;
                } else {
                    cur_pc = 0x8027B2C8;
                }
            }
            0x8027B2C8 => {
                cyc += 3;
                n.fpu_s(7, 6, 18, 0);
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x4C));
                cur_pc = 0x8027B2D0;
            }
            0x8027B2D0 => {
                cyc += 7;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_mtc1(8, 0u32);
                n.fpu_lwc1(10, (n.r[15] as u32).wrapping_add(0x18));
                n.fpu_s(60, 0, 10, 8);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x48));
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027B2F4;
                } else {
                    cur_pc = 0x8027B2EC;
                }
            }
            0x8027B2EC => {
                cyc += 3;
                n.fpu_s(7, 16, 10, 0);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x48));
                cur_pc = 0x8027B2F4;
            }
            0x8027B2F4 => {
                cyc += 6;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x50));
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_s(60, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B334; return;
                } else {
                    cur_pc = 0x8027B30C;
                }
            }
            0x8027B30C => {
                cyc += 5;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_s(60, 0, 6, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027B328;
                } else {
                    cur_pc = 0x8027B320;
                }
            }
            0x8027B320 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), 0u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B360; return;
                } else {
                    cur_pc = 0x8027B328;
                }
            }
            0x8027B328 => {
                cyc += 3;
                n.r[24] = 0x2u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[24] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B360; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027B334; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b334(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B334 => {
                cyc += 6;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_s(60, 0, 10, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027B358;
                } else {
                    cur_pc = 0x8027B34C;
                }
            }
            0x8027B34C => {
                cyc += 3;
                n.r[25] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[25] as u32);
                if b_taken {
                    cur_pc = 0x8027B360;
                } else {
                    cur_pc = 0x8027B358;
                }
            }
            0x8027B358 => {
                cyc += 3;
                n.r[8] = 0x2u64;
                n.w32((n.r[29] as u32).wrapping_add(0x58), n.r[8] as u32);
                cur_pc = 0x8027B360;
            }
            0x8027B360 => {
                cyc += 14;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, n.r[12] as u32);
                n.fpu_ldc1(4, (n.r[1] as u32).wrapping_sub(0x3948));
                n.fpu_s(33, 18, 16, 0);
                n.fpu_d(60, 0, 18, 4);
                let b_taken = !n.fpu_cond();
                n.r[1] = 0xFFFFFFFF80310000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B3B4; return;
                } else {
                    cur_pc = 0x8027B398;
                }
            }
            0x8027B398 => {
                cyc += 5;
                n.fpu_ldc1(6, (n.r[1] as u32).wrapping_sub(0x3940));
                n.fpu_d(60, 0, 6, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B3B4; return;
                } else {
                    cur_pc = 0x8027B3AC;
                }
            }
            0x8027B3AC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B5B4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027B3B4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b3b4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B3B4 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[1] = 0x3FF00000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, n.r[24] as u32);
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_mtc1(16, 0u32);
                n.fpu_s(33, 10, 8, 0);
                n.r[1] = 0x3F800000u64;
                n.fpu_d(3, 4, 16, 10);
                n.fpu_mtc1(6, n.r[1] as u32);
                n.fpu_d(32, 18, 4, 0);
                n.fpu_swc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_swc1(6, n.r[24] as u32);
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[29] as u32).wrapping_add(0x54));
                n.r[10] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[9] as u32).wrapping_add(0x4));
                n.fpu_s(2, 10, 8, 16);
                n.fpu_swc1(10, (n.r[9] as u32).wrapping_add(0x4));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x54));
                n.r[14] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027B434; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b434(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B434 => {
                cyc += 17;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[13] as u32).wrapping_add(0x8));
                n.fpu_s(2, 6, 4, 18);
                n.fpu_swc1(6, (n.r[13] as u32).wrapping_add(0x8));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x54));
                n.r[8] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(8, n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x5C), 0u32);
                cur_pc = 0x8027B474;
            }
            0x8027B474 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                let b_taken = n.r[12] == n.r[11];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B57C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027B484; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b484(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B484 => {
                cyc += 33;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, n.r[15] as u32);
                n.fpu_mtc1(4, 0u32);
                n.fpu_s(7, 10, 16, 0);
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x54));
                n.fpu_swc1(4, n.r[15] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[12] as u32).wrapping_add(0x4));
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x54));
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 16, 8, 6);
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[10] as u32).wrapping_add(0x4));
                n.fpu_s(0, 10, 18, 16);
                n.fpu_swc1(10, (n.r[10] as u32).wrapping_add(0x4));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[9] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027B504; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b504(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B504 => {
                cyc += 31;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[8] as u32).wrapping_add(0x8));
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x54));
                n.r[15] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_s(2, 18, 6, 8);
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[24] as u32).wrapping_add(0x8));
                n.fpu_s(0, 16, 4, 18);
                n.fpu_swc1(16, (n.r[24] as u32).wrapping_add(0x8));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[29] as u32).wrapping_add(0x54));
                n.r[10] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, n.r[25] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.fpu_s(2, 8, 10, 6);
                n.r[9] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(8, n.r[24] as u32);
                cur_pc = 0x8027B57C;
            }
            0x8027B57C => {
                cyc += 3;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                cur_pc = 0x8027B584;
            }
            0x8027B584 => {
                cyc += 3;
                n.r[1] = if (n.r[12] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B474; return;
                } else {
                    cur_pc = 0x8027B590;
                }
            }
            0x8027B590 => {
                cyc += 4;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x64)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027B5A0u64;
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0x58)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027AC00; return;
            }
            0x8027B5A0 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B5B0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027B5A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b5a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B5A8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    cur_pc = 0x8027B5B4;
                } else {
                    cur_pc = 0x8027B5B0;
                }
            }
            0x8027B5B0 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x8027B5B4;
            }
            0x8027B5B4 => {
                cyc += 7;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.fpu_ldc1(20, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_ldc1(22, (n.r[29] as u32).wrapping_add(0x18));
                n.fpu_ldc1(24, (n.r[29] as u32).wrapping_add(0x20));
                n.fpu_ldc1(26, (n.r[29] as u32).wrapping_add(0x28));
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027B5D0 => {
                cyc += 5;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32(n.r[7] as u32, n.r[14] as u32);
                n.fpu_lwc1(4, (n.r[4] as u32).wrapping_add(0x3C));
                n.fpu_mtc1(6, 0u32);
                cur_pc = 0x8027B5E0;
            }
            0x8027B5E0 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFE8)) as i32 as i64 as u64;
                n.fpu_s(60, 0, 6, 4);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027B5FC;
                } else {
                    cur_pc = 0x8027B5F4;
                }
            }
            0x8027B5F4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.fpu_lwc1(12, (n.r[4] as u32).wrapping_add(0x3C));
                if b_taken {
                    cur_pc = 0x8027B604;
                } else {
                    cur_pc = 0x8027B5FC;
                }
            }
            0x8027B5FC => {
                cyc += 3;
                n.fpu_lwc1(12, (n.r[4] as u32).wrapping_add(0x3C));
                n.fpu_s(7, 12, 12, 0);
                cur_pc = 0x8027B604;
            }
            0x8027B604 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3938));
                n.fpu_s(33, 8, 12, 0);
                n.fpu_d(60, 0, 8, 10);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B740; return;
                } else {
                    cur_pc = 0x8027B620;
                }
            }
            0x8027B620 => {
                cyc += 4;
                n.fpu_mtc1(16, 0u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.fpu_swc1(16, (n.r[29] as u32).wrapping_add(0x8));
                n.cycles = cyc; n.pc = 0x8027B62C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b62c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B62C => {
                cyc += 9;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x8));
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[25] as u32).wrapping_add(0xC));
                n.fpu_s(60, 0, 4, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027B66C;
                } else {
                    cur_pc = 0x8027B650;
                }
            }
            0x8027B650 => {
                cyc += 7;
                n.w32(n.r[7] as u32, n.r[15] as u32);
                n.r[8] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[10] as u32).wrapping_add(0xC));
                let b_taken = 0u64 == 0u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0x8));
                if b_taken {
                    cur_pc = 0x8027B6B0;
                } else {
                    cur_pc = 0x8027B66C;
                }
            }
            0x8027B66C => {
                cyc += 10;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x8));
                n.r[12] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[13] as u32).wrapping_add(0xC));
                n.fpu_s(7, 16, 10, 0);
                n.fpu_s(60, 0, 8, 16);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027B6B0;
                } else {
                    cur_pc = 0x8027B694;
                }
            }
            0x8027B694 => {
                cyc += 8;
                n.w32(n.r[7] as u32, n.r[11] as u32);
                n.r[14] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[25] as u32).wrapping_add(0xC));
                n.fpu_s(7, 4, 18, 0);
                n.fpu_swc1(4, (n.r[29] as u32).wrapping_add(0x8));
                cur_pc = 0x8027B6B0;
            }
            0x8027B6B0 => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[8] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[8] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027B62C; return; }
                    cur_pc = 0x8027B62C;
                } else {
                    cur_pc = 0x8027B6C4;
                }
            }
            0x8027B6C4 => {
                cyc += 3;
                n.r[9] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                let b_taken = (n.r[9] as i64) >= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B6D8; return;
                } else {
                    cur_pc = 0x8027B6D0;
                }
            }
            0x8027B6D0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027B874; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027B6D8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b6d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B6D8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x10), 0u32);
                cur_pc = 0x8027B6DC;
            }
            0x8027B6DC => {
                cyc += 25;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[13] as u32).wrapping_add(0x30));
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[29] as u32).wrapping_add(0xC));
                n.r[11] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.r[14] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, n.r[25] as u32);
                n.fpu_swc1(10, (n.r[15] as u32).wrapping_add(0x30));
                n.r[8] = n.r32(n.r[7] as u32) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0xC));
                n.r[9] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[4] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(8, n.r[14] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027B6DC; return; }
                    cur_pc = 0x8027B6DC;
                } else {
                    n.cycles = cyc; n.pc = 0x8027B740; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b740(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B740 => {
                cyc += 33;
                n.fpu_lwc1(16, (n.r[4] as u32).wrapping_add(0xC));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(17, n.r[1] as u32);
                n.fpu_s(7, 18, 16, 0);
                n.fpu_mtc1(16, 0u32);
                n.fpu_swc1(18, n.r[5] as u32);
                n.fpu_lwc1(4, (n.r[4] as u32).wrapping_add(0x1C));
                n.r[1] = 0x3F800000u64;
                n.fpu_s(7, 6, 4, 0);
                n.fpu_swc1(6, (n.r[5] as u32).wrapping_add(0x4));
                n.fpu_lwc1(10, (n.r[4] as u32).wrapping_add(0x2C));
                n.fpu_s(7, 8, 10, 0);
                n.fpu_swc1(8, (n.r[5] as u32).wrapping_add(0x8));
                n.fpu_lwc1(18, (n.r[4] as u32).wrapping_add(0x3C));
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 4, 18, 0);
                n.fpu_mtc1(18, n.r[1] as u32);
                n.fpu_d(3, 6, 16, 4);
                n.fpu_d(32, 10, 6, 0);
                n.fpu_swc1(10, n.r[6] as u32);
                n.fpu_swc1(8, (n.r[4] as u32).wrapping_add(0x2C));
                n.fpu_lwc1(12, (n.r[4] as u32).wrapping_add(0x2C));
                n.fpu_swc1(18, (n.r[4] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(16, (n.r[4] as u32).wrapping_add(0x30));
                n.fpu_swc1(12, (n.r[4] as u32).wrapping_add(0x1C));
                n.fpu_swc1(12, (n.r[4] as u32).wrapping_add(0xC));
                n.fpu_lwc1(4, n.r[6] as u32);
                n.fpu_lwc1(10, (n.r[4] as u32).wrapping_add(0x34));
                n.fpu_s(2, 6, 16, 4);
                n.fpu_lwc1(16, (n.r[4] as u32).wrapping_add(0x38));
                n.fpu_swc1(6, (n.r[4] as u32).wrapping_add(0x30));
                n.fpu_lwc1(8, n.r[6] as u32);
                cur_pc = 0x8027B7C0;
            }
            0x8027B7C0 => {
                cyc += 7;
                n.fpu_s(2, 18, 10, 8);
                n.fpu_swc1(18, (n.r[4] as u32).wrapping_add(0x34));
                n.fpu_lwc1(4, n.r[6] as u32);
                n.fpu_s(2, 6, 16, 4);
                n.fpu_swc1(6, (n.r[4] as u32).wrapping_add(0x38));
                n.w32((n.r[29] as u32).wrapping_add(0x14), 0u32);
                n.cycles = cyc; n.pc = 0x8027B7D8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b7d8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B7D8 => {
                cyc += 27;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_lwc1(10, n.r[5] as u32);
                n.r[15] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[8] as u32).wrapping_add(0x30));
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, n.r[9] as u32);
                n.fpu_s(2, 18, 10, 8);
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_s(0, 4, 16, 18);
                n.fpu_swc1(4, n.r[13] as u32);
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[5] as u32).wrapping_add(0x4));
                n.r[11] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[14] as u32).wrapping_add(0x30));
                n.r[24] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[24] as u32).wrapping_add(0x10));
                n.fpu_s(2, 8, 6, 10);
                n.r[25] = ((n.r[4] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_s(0, 18, 16, 8);
                n.fpu_swc1(18, (n.r[25] as u32).wrapping_add(0x10));
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[5] as u32).wrapping_add(0x8));
                n.r[8] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                cur_pc = 0x8027B840;
            }
            0x8027B840 => {
                cyc += 7;
                n.fpu_lwc1(6, (n.r[9] as u32).wrapping_add(0x30));
                n.r[15] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[15] as u32).wrapping_add(0x20));
                n.fpu_s(2, 10, 4, 6);
                n.r[13] = ((n.r[4] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.fpu_s(0, 8, 16, 10);
                cur_pc = 0x8027B858;
            }
            0x8027B858 => {
                cyc += 6;
                n.fpu_swc1(8, (n.r[13] as u32).wrapping_add(0x20));
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x14)) as i32 as i64 as u64;
                n.r[14] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[14] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027B7D8; return; }
                    cur_pc = 0x8027B7D8;
                } else {
                    cur_pc = 0x8027B870;
                }
            }
            0x8027B870 => {
                cyc += 2;
                n.r[2] = 0x1u64;
                n.cycles = cyc; n.pc = 0x8027B874; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b874(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B874 => {
                cyc += 2;
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027B87C => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF18)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xE8), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xEC), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[16] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0xA4), 0u32);
                cur_pc = 0x8027B894;
            }
            0x8027B894 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), 0u32);
                cur_pc = 0x8027B898;
            }
            0x8027B898 => {
                cyc += 25;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xEC)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(4, n.r[10] as u32);
                n.r[11] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(4, (n.r[12] as u32).wrapping_add(0xA8));
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.fpu_mtc1(6, 0u32);
                n.r[14] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[8] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(6, n.r[24] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027B898; return; }
                    cur_pc = 0x8027B898;
                } else {
                    cur_pc = 0x8027B8FC;
                }
            }
            0x8027B8FC => {
                cyc += 5;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[15] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[15] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027B894; return; }
                    cur_pc = 0x8027B894;
                } else {
                    n.cycles = cyc; n.pc = 0x8027B910; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b910(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B910 => {
                cyc += 23;
                n.r[1] = 0x3F800000u64;
                n.fpu_mtc1(8, n.r[1] as u32);
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[1] as u32);
                n.fpu_mtc1(16, n.r[1] as u32);
                n.fpu_swc1(8, n.r[13] as u32);
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[1] as u32);
                n.r[10] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[14] as u32).wrapping_add(0x14));
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.fpu_mtc1(8, 0u32);
                n.fpu_mtc1(9, 0u32);
                n.fpu_swc1(16, (n.r[25] as u32).wrapping_add(0x28));
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[16] = 0u64;
                n.fpu_swc1(18, (n.r[8] as u32).wrapping_add(0x3C));
                n.fpu_lwc1(4, (n.r[10] as u32).wrapping_add(0xC));
                n.fpu_s(33, 6, 4, 0);
                n.fpu_d(50, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027B970;
                } else {
                    cur_pc = 0x8027B96C;
                }
            }
            0x8027B96C => {
                cyc += 2;
                n.r[16] = 0x1u64;
                cur_pc = 0x8027B970;
            }
            0x8027B970 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BA04; return;
                } else {
                    cur_pc = 0x8027B978;
                }
            }
            0x8027B978 => {
                cyc += 9;
                n.fpu_lwc1(10, (n.r[10] as u32).wrapping_add(0x1C));
                n.fpu_mtc1(19, 0u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 16, 10, 0);
                n.r[16] = 0u64;
                n.fpu_d(50, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027B9A0;
                } else {
                    cur_pc = 0x8027B99C;
                }
            }
            0x8027B99C => {
                cyc += 2;
                n.r[16] = 0x1u64;
                cur_pc = 0x8027B9A0;
            }
            0x8027B9A0 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BA04; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027B9A8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027b9a8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027B9A8 => {
                cyc += 9;
                n.fpu_lwc1(4, (n.r[10] as u32).wrapping_add(0x2C));
                n.fpu_mtc1(9, 0u32);
                n.fpu_mtc1(8, 0u32);
                n.fpu_s(33, 6, 4, 0);
                n.r[16] = 0u64;
                n.fpu_d(50, 0, 6, 8);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027B9D0;
                } else {
                    cur_pc = 0x8027B9CC;
                }
            }
            0x8027B9CC => {
                cyc += 2;
                n.r[16] = 0x1u64;
                cur_pc = 0x8027B9D0;
            }
            0x8027B9D0 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8027BA04;
                } else {
                    cur_pc = 0x8027B9D8;
                }
            }
            0x8027B9D8 => {
                cyc += 10;
                n.fpu_lwc1(10, (n.r[10] as u32).wrapping_add(0x3C));
                n.r[1] = 0x3FF00000u64;
                n.fpu_mtc1(19, n.r[1] as u32);
                n.fpu_mtc1(18, 0u32);
                n.fpu_s(33, 16, 10, 0);
                n.r[16] = 0u64;
                n.fpu_d(50, 0, 16, 18);
                let b_taken = !n.fpu_cond();
                if b_taken {
                    cur_pc = 0x8027BA04;
                } else {
                    cur_pc = 0x8027BA00;
                }
            }
            0x8027BA00 => {
                cyc += 2;
                n.r[16] = 0x1u64;
                cur_pc = 0x8027BA04;
            }
            0x8027BA04 => {
                cyc += 4;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[16] as u32);
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BA38; return;
                } else {
                    cur_pc = 0x8027BA14;
                }
            }
            0x8027BA14 => {
                cyc += 5;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[6] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027BA28u64;
                n.r[7] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027B5D0; return;
            }
            0x8027BA28 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BA38; return;
                } else {
                    cur_pc = 0x8027BA30;
                }
            }
            0x8027BA30 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BCD0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027BA38; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027ba38(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BA38 => {
                cyc += 14;
                n.r[9] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[9] as u32).wrapping_add(0x30));
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.fpu_swc1(4, n.r[11] as u32);
                n.fpu_lwc1(6, (n.r[12] as u32).wrapping_add(0x34));
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.fpu_swc1(6, (n.r[15] as u32).wrapping_add(0x4));
                n.fpu_lwc1(8, (n.r[13] as u32).wrapping_add(0x38));
                n.r[14] = ((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.fpu_swc1(8, (n.r[14] as u32).wrapping_add(0x8));
                n.w32((n.r[29] as u32).wrapping_add(0xA4), 0u32);
                cur_pc = 0x8027BA6C;
            }
            0x8027BA6C => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), 0u32);
                cur_pc = 0x8027BA70;
            }
            0x8027BA70 => {
                cyc += 18;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[8] = ((n.r[25] as u32) << 4) as i32 as i64 as u64;
                n.r[24] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[11] as u32).wrapping_add(0xA8));
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[13] as u32).wrapping_add(0x78));
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027BA70; return; }
                    cur_pc = 0x8027BA70;
                } else {
                    cur_pc = 0x8027BAB8;
                }
            }
            0x8027BAB8 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[9] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027BA6C; return; }
                    cur_pc = 0x8027BA6C;
                } else {
                    cur_pc = 0x8027BACC;
                }
            }
            0x8027BACC => {
                cyc += 3;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027BAD8u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027B200; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027bad8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BAD8 => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    cur_pc = 0x8027BAE8;
                } else {
                    cur_pc = 0x8027BAE0;
                }
            }
            0x8027BAE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BCD0; return;
                } else {
                    cur_pc = 0x8027BAE8;
                }
            }
            0x8027BAE8 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), 0u32);
                cur_pc = 0x8027BAEC;
            }
            0x8027BAEC => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), 0u32);
                cur_pc = 0x8027BAF0;
            }
            0x8027BAF0 => {
                cyc += 19;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[13] as u32).wrapping_add(0x54));
                n.r[10] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(16, n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[25] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[25] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027BAF0; return; }
                    cur_pc = 0x8027BAF0;
                } else {
                    cur_pc = 0x8027BB3C;
                }
            }
            0x8027BB3C => {
                cyc += 5;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[13] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027BAEC; return; }
                    cur_pc = 0x8027BAEC;
                } else {
                    cur_pc = 0x8027BB50;
                }
            }
            0x8027BB50 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), 0u32);
                cur_pc = 0x8027BB54;
            }
            0x8027BB54 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), 0u32);
                n.cycles = cyc; n.pc = 0x8027BB58; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027bb58(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BB58 => {
                cyc += 23;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[25] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[10] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[25] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[29] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[29] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(6, (n.r[13] as u32).wrapping_add(0x54));
                n.fpu_lwc1(4, (n.r[12] as u32).wrapping_add(0x2C));
                n.r[8] = ((n.r[11] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(18, (n.r[8] as u32).wrapping_add(0x30));
                n.fpu_s(2, 8, 4, 6);
                n.fpu_s(1, 10, 18, 8);
                n.fpu_swc1(10, (n.r[8] as u32).wrapping_add(0x30));
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xA0)) as i32 as i64 as u64;
                n.r[11] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA0), n.r[11] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027BB58; return; }
                    cur_pc = 0x8027BB58;
                } else {
                    cur_pc = 0x8027BBB4;
                }
            }
            0x8027BBB4 => {
                cyc += 5;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (3i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BB54; return;
                } else {
                    cur_pc = 0x8027BBC8;
                }
            }
            0x8027BBC8 => {
                cyc += 3;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x9C)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BCCC; return;
                } else {
                    cur_pc = 0x8027BBD4;
                }
            }
            0x8027BBD4 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), 0u32);
                n.cycles = cyc; n.pc = 0x8027BBD8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027bbd8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BBD8 => {
                cyc += 32;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[8] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[25] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, n.r[13] as u32);
                n.fpu_lwc1(4, n.r[8] as u32);
                n.fpu_lwc1(18, (n.r[13] as u32).wrapping_add(0x4));
                n.fpu_lwc1(8, (n.r[8] as u32).wrapping_add(0x4));
                n.fpu_s(2, 6, 4, 16);
                n.fpu_lwc1(16, (n.r[13] as u32).wrapping_add(0x8));
                n.fpu_s(2, 10, 8, 18);
                n.fpu_lwc1(8, (n.r[8] as u32).wrapping_add(0x8));
                n.fpu_s(2, 18, 8, 16);
                n.fpu_s(0, 4, 6, 10);
                n.fpu_lwc1(10, (n.r[13] as u32).wrapping_add(0xC));
                n.fpu_s(0, 6, 4, 18);
                n.fpu_s(0, 8, 10, 6);
                n.fpu_swc1(8, (n.r[13] as u32).wrapping_add(0xC));
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x50));
                n.r[9] = ((n.r[11] as u32) << 4) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(16, (n.r[12] as u32).wrapping_add(0xC));
                n.fpu_s(2, 18, 16, 4);
                n.fpu_swc1(18, (n.r[12] as u32).wrapping_add(0xC));
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[10] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027BBD8; return; }
                    cur_pc = 0x8027BBD8;
                } else {
                    cur_pc = 0x8027BC58;
                }
            }
            0x8027BC58 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let b_taken = (n.r[25] as i64) < 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BCCC; return;
                } else {
                    cur_pc = 0x8027BC64;
                }
            }
            0x8027BC64 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), 0u32);
                n.cycles = cyc; n.pc = 0x8027BC68; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027bc68(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BC68 => {
                cyc += 25;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[13] = ((n.r[8] as u32) << 4) as i32 as i64 as u64;
                n.r[11] = ((n.r[15] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[11] as u32).wrapping_add(0xC));
                n.r[9] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(10, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_lwc1(6, n.r[12] as u32);
                n.fpu_swc1(6, (n.r[11] as u32).wrapping_add(0xC));
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                n.fpu_lwc1(8, (n.r[29] as u32).wrapping_add(0x4C));
                n.r[25] = ((n.r[10] as u32) << 4) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.fpu_swc1(8, n.r[14] as u32);
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0xA4)) as i32 as i64 as u64;
                n.r[12] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if (n.r[12] as i64) < (4i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0xA4), n.r[12] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027BC68; return; }
                    cur_pc = 0x8027BC68;
                } else {
                    cur_pc = 0x8027BCCC;
                }
            }
            0x8027BCCC => {
                cyc += 2;
                n.r[2] = 0x1u64;
                cur_pc = 0x8027BCD0;
            }
            0x8027BCD0 => {
                cyc += 5;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[16] = n.r32((n.r[29] as u32).wrapping_add(0x18)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xE8)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027BCF0 => {
                cyc += 8;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFC8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x38), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x3C), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[6] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x34), 0u32);
                n.w8((n.r[29] as u32).wrapping_add(0x33), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x8027BD0C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027bd0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BD0C => {
                cyc += 11;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x3C98)) as u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                let b_taken = n.r[24] != n.r[25];
                if b_taken {
                    cur_pc = 0x8027BD44;
                } else {
                    cur_pc = 0x8027BD38;
                }
            }
            0x8027BD38 => {
                cyc += 3;
                n.r[8] = 0x1u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x33), n.r[8] as u8);
                if b_taken {
                    cur_pc = 0x8027BD50;
                } else {
                    cur_pc = 0x8027BD44;
                }
            }
            0x8027BD44 => {
                cyc += 4;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[10] = ((n.r[9] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[10] as u32);
                cur_pc = 0x8027BD50;
            }
            0x8027BD50 => {
                cyc += 4;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[1] = if (n.r[11] as i64) < (11i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8027BD6C;
                } else {
                    cur_pc = 0x8027BD60;
                }
            }
            0x8027BD60 => {
                cyc += 3;
                n.r[12] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                let b_taken = n.r[12] == 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027BD0C; return; }
                    cur_pc = 0x8027BD0C;
                } else {
                    cur_pc = 0x8027BD6C;
                }
            }
            0x8027BD6C => {
                cyc += 3;
                n.r[13] = n.r8((n.r[29] as u32).wrapping_add(0x33)) as u64;
                let b_taken = n.r[13] != 0u64;
                if b_taken {
                    cur_pc = 0x8027BD80;
                } else {
                    cur_pc = 0x8027BD78;
                }
            }
            0x8027BD78 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BE3C; return;
                } else {
                    cur_pc = 0x8027BD80;
                }
            }
            0x8027BD80 => {
                cyc += 12;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x34)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80300000u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(0xFFFFC360)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[15] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r32(n.r[25] as u32) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[8] as u32);
                n.r[9] = n.r32((n.r[25] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                let b_taken = n.r[8] == n.r[9];
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[9] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027BE38; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027BDB0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027bdb0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BDB0 => {
                cyc += 6;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r16((n.r[29] as u32).wrapping_add(0x3E)) as i16 as i64 as u64;
                n.r[12] = n.r16((n.r[11] as u32).wrapping_add(0xC)) as i16 as i64 as u64;
                n.r[1] = if (n.r[10] as i64) < (n.r[12] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8027BE1C;
                } else {
                    cur_pc = 0x8027BDC8;
                }
            }
            0x8027BDC8 => {
                cyc += 4;
                n.r[13] = n.r16((n.r[11] as u32).wrapping_add(0xE)) as i16 as i64 as u64;
                n.r[1] = if (n.r[13] as i64) < (n.r[10] as i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x8027BE1C;
                } else {
                    cur_pc = 0x8027BDD8;
                }
            }
            0x8027BDD8 => {
                cyc += 13;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_add(0x4)) as i16 as i64 as u64;
                n.r[6] = n.r16(n.r[11] as u32) as i16 as i64 as u64;
                n.r[7] = n.r16((n.r[11] as u32).wrapping_add(0x2)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.r[15] = n.r16((n.r[11] as u32).wrapping_add(0x6)) as i16 as i64 as u64;
                n.r[4] = n.r16((n.r[29] as u32).wrapping_add(0x3A)) as i16 as i64 as u64;
                n.r[5] = n.r16((n.r[29] as u32).wrapping_add(0x42)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[24] = n.r16((n.r[11] as u32).wrapping_add(0x8)) as i16 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.r[25] = n.r16((n.r[11] as u32).wrapping_add(0xA)) as i16 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8027BE0Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.cycles = cyc; n.pc = 0x802AC4C4; return;
            }
            0x8027BE0C => {
                cyc += 2;
                let b_taken = n.r[2] == 0u64;
                if b_taken {
                    cur_pc = 0x8027BE1C;
                } else {
                    cur_pc = 0x8027BE14;
                }
            }
            0x8027BE14 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[2] = 0x1u64;
                if b_taken {
                    cur_pc = 0x8027BE3C;
                } else {
                    cur_pc = 0x8027BE1C;
                }
            }
            0x8027BE1C => {
                cyc += 7;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x10)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[9] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x2C)) as i32 as i64 as u64;
                let b_taken = n.r[12] != n.r[10];
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x8027BDB0; return; }
                    cur_pc = 0x8027BDB0;
                } else {
                    cur_pc = 0x8027BE38;
                }
            }
            0x8027BE38 => {
                cyc += 2;
                n.r[2] = 0u64;
                cur_pc = 0x8027BE3C;
            }
            0x8027BE3C => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x24)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x38)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027be4c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BE4C => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x2370), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x236F), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x236E), 0u64 as u8);
                cur_pc = 0x8027BE64;
            }
            0x8027BE64 => {
                cyc += 6;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFF8)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFFFFFFFFFFu64;
                n.w32((n.r[1] as u32).wrapping_sub(0x236C), n.r[14] as u32);
                let j_tgt = n.r[31] as u32;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x8027BE7C => {
                cyc += 16;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF70)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x90), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[5] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x98), n.r[6] as u32);
                n.r[6] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x24), n.r[31] as u32);
                n.r[24] = ((n.r[6] as i32) >> 5) as i64 as u64;
                n.r[15] = ((n.r[5] as i32) >> 5) as i64 as u64;
                n.r[14] = ((n.r[4] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x9C), n.r[7] as u32);
                n.r[4] = n.r[14];
                n.r[5] = n.r[15];
                n.r[31] = 0xFFFFFFFF8027BEBCu64;
                n.r[6] = n.r[24];
                n.cycles = cyc; n.pc = 0x8027BCF0; return;
            }
            0x8027BEBC => {
                cyc += 2;
                let b_taken = n.r[2] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x8027C4B8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8027BEC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027bec4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BEC4 => {
                cyc += 20;
                n.r[25] = n.r16((n.r[29] as u32).wrapping_add(0xB2)) as i16 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(10, (n.r[1] as u32).wrapping_sub(0x3930));
                n.fpu_mtc1(4, n.r[25] as u32);
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.fpu_ldc1(18, (n.r[1] as u32).wrapping_sub(0x3928));
                n.fpu_w(32, 6, 4);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = 0x3F800000u64;
                n.fpu_s(33, 8, 6, 0);
                n.fpu_d(3, 16, 8, 10);
                n.fpu_mtc1(8, 0u32);
                n.fpu_swc1(8, (n.r[29] as u32).wrapping_add(0x10));
                n.fpu_d(2, 4, 16, 18);
                n.fpu_d(32, 6, 4, 0);
                n.r[5] = n.fpu_mfc1(6);
                n.r[31] = 0xFFFFFFFF8027BF14u64;
                n.cycles = cyc; n.pc = 0x802D5410; return;
            }
            0x8027BF14 => {
                cyc += 18;
                n.r[8] = n.r16((n.r[29] as u32).wrapping_add(0x9A)) as i16 as i64 as u64;
                n.r[9] = n.r16((n.r[29] as u32).wrapping_add(0x9E)) as i16 as i64 as u64;
                n.r[10] = ((n.r[29] as u32).wrapping_add(0x4C)) as i32 as i64 as u64;
                n.fpu_mtc1(10, n.r[8] as u32);
                n.fpu_mtc1(16, n.r[9] as u32);
                n.r[11] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.fpu_w(32, 10, 10);
                n.r[12] = ((n.r[29] as u32).wrapping_add(0x48)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[12] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[10] as u32);
                n.fpu_w(32, 16, 16);
                n.r[5] = n.fpu_mfc1(10);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = n.fpu_mfc1(16);
                n.r[31] = 0xFFFFFFFF8027BF5Cu64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027bf5c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BF5C => {
                cyc += 18;
                n.r[13] = n.r16((n.r[29] as u32).wrapping_add(0xA2)) as i16 as i64 as u64;
                n.r[14] = n.r16((n.r[29] as u32).wrapping_add(0xA6)) as i16 as i64 as u64;
                n.r[15] = ((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.fpu_mtc1(18, n.r[13] as u32);
                n.fpu_mtc1(4, n.r[14] as u32);
                n.r[24] = ((n.r[29] as u32).wrapping_add(0x3C)) as i32 as i64 as u64;
                n.fpu_w(32, 18, 18);
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.fpu_w(32, 4, 4);
                n.r[5] = n.fpu_mfc1(18);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[6] = 0x0u64;
                n.r[7] = n.fpu_mfc1(4);
                n.r[31] = 0xFFFFFFFF8027BFA4u64;
                n.cycles = cyc; n.pc = 0x802D5600; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8027bfa4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8027BFA4 => {
                cyc += 33;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0xA8)) as i32 as i64 as u64;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0xAC)) as i32 as i64 as u64;
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x4C));
                n.fpu_mtc1(6, n.r[8] as u32);
                n.fpu_mtc1(4, n.r[12] as u32);
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x94)) as i32 as i64 as u64;
                n.fpu_w(32, 8, 6);
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x50)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as i32) >> 5) as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x94), n.r[13] as u32);
                n.fpu_w(32, 6, 4);
                n.fpu_lwc1(4, (n.r[29] as u32).wrapping_add(0x44));
                n.fpu_s(0, 16, 8, 10);
                n.fpu_lwc1(10, (n.r[29] as u32).wrapping_add(0x48));
                n.fpu_s(13, 18, 16, 0);
                n.fpu_s(0, 16, 6, 10);
                n.r[10] = n.fpu_mfc1(18);
                n.fpu_s(0, 10, 8, 4);
                n.r[11] = ((n.r[10] as i32) >> 5) as i64 as u64;
                n.w16((n.r[29] as u32).wrapping_add(0x32), n.r[11] as u16);
                n.fpu_s(13, 18, 16, 0);
                n.fpu_s(13, 16, 10, 0);
                n.r[14] = n.fpu_mfc1(18);
                n.fpu_lwc1(18, (n.r[29] as u32).wrapping_add(0x40));
                n.r[15] = ((n.r[14] as i32) >> 5) as i64 as u64;
                n.fpu_s(0, 8, 6, 18);
                n.r[14] = n.r8((n.r[29] as u32).wrapping_add(0xB7)) as u64;
                n.r[25] = n.fpu_mfc1(16);
                n.w16((n.r[29] as u32).wrapping_add(0x30), n.r[15] as u16);
                n.fpu_s(13, 4, 8, 0);
                n.fpu_mtc1(10, n.r[14] as u32);
                n.r[8] = ((n.r[25] as i32) >> 5) as i64 as u64;
                n.cycles = cyc; n.pc = 0x8027C024; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

