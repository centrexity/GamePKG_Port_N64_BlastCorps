// Statically recompiled MIPS III (VR4300) code for Blast Corps (USA) (Rev 1).
// Generated offline by dev/src/bin/recompiler.rs. Zero runtime emulation.

use crate::n64::N64;

pub fn dispatch(n: &mut N64) {
    loop {
        let v_pc = n.pc;
        if v_pc < 0x80245394 {
            if v_pc < 0x80244C5C {
                if v_pc < 0x80244A8C {
                    if v_pc < 0x80244998 {
                        if v_pc >= 0x802447C0 && v_pc <= 0x80244854 { f_802447c0(n); }
                        else                         if v_pc >= 0x80244860 && v_pc <= 0x80244908 { f_80244860(n); }
                        else                         if v_pc >= 0x80244910 && v_pc <= 0x80244980 { f_80244910(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80244998 && v_pc <= 0x80244A08 { f_80244998(n); }
                        else                         if v_pc >= 0x80244A0C && v_pc <= 0x80244A3C { f_80244a0c(n); }
                        else                         if v_pc >= 0x80244A40 && v_pc <= 0x80244A78 { f_80244a40(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80244B5C {
                        if v_pc >= 0x80244A8C && v_pc <= 0x80244ABC { f_80244a8c(n); }
                        else                         if v_pc >= 0x80244AC0 && v_pc <= 0x80244AF4 { f_80244ac0(n); }
                        else                         if v_pc >= 0x80244AFC && v_pc <= 0x80244B54 { f_80244afc(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80244B5C && v_pc <= 0x80244BA4 { f_80244b5c(n); }
                        else                         if v_pc >= 0x80244BAC && v_pc <= 0x80244BF4 { f_80244bac(n); }
                        else                         if v_pc >= 0x80244C04 && v_pc <= 0x80244C54 { f_80244c04(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80244F90 {
                    if v_pc < 0x80244DE0 {
                        if v_pc >= 0x80244C5C && v_pc <= 0x80244CD0 { f_80244c5c(n); }
                        else                         if v_pc >= 0x80244CE8 && v_pc <= 0x80244D54 { f_80244ce8(n); }
                        else                         if v_pc >= 0x80244D6C && v_pc <= 0x80244DD8 { f_80244d6c(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80244DE0 && v_pc <= 0x80244E44 { f_80244de0(n); }
                        else                         if v_pc >= 0x80244E50 && v_pc <= 0x80244EE0 { f_80244e50(n); }
                        else                         if v_pc >= 0x80244EF8 && v_pc <= 0x80244F78 { f_80244ef8(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80245168 {
                        if v_pc >= 0x80244F90 && v_pc <= 0x80245038 { f_80244f90(n); }
                        else                         if v_pc >= 0x80245040 && v_pc <= 0x802450C0 { f_80245040(n); }
                        else                         if v_pc >= 0x802450C8 && v_pc <= 0x80245154 { f_802450c8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80245168 && v_pc <= 0x802451E4 { f_80245168(n); }
                        else                         if v_pc >= 0x802451F4 && v_pc <= 0x80245298 { f_802451f4(n); }
                        else                         if v_pc >= 0x802452A0 && v_pc <= 0x8024531C { f_802452a0(n); }
                        else                         if v_pc >= 0x80245330 && v_pc <= 0x8024538C { f_80245330(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        } else {
            if v_pc < 0x802459EC {
                if v_pc < 0x802456E8 {
                    if v_pc < 0x80245548 {
                        if v_pc >= 0x80245394 && v_pc <= 0x802453E0 { f_80245394(n); }
                        else                         if v_pc >= 0x80245408 && v_pc <= 0x80245498 { f_80245408(n); }
                        else                         if v_pc >= 0x802454AC && v_pc <= 0x80245534 { f_802454ac(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80245548 && v_pc <= 0x802455BC { f_80245548(n); }
                        else                         if v_pc >= 0x802455C4 && v_pc <= 0x80245640 { f_802455c4(n); }
                        else                         if v_pc >= 0x80245654 && v_pc <= 0x802456E0 { f_80245654(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80245894 {
                        if v_pc >= 0x802456E8 && v_pc <= 0x80245758 { f_802456e8(n); }
                        else                         if v_pc >= 0x8024577C && v_pc <= 0x80245798 { f_8024577c(n); }
                        else                         if v_pc >= 0x802457EC && v_pc <= 0x80245840 { f_802457ec(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80245894 && v_pc <= 0x80245934 { f_80245894(n); }
                        else                         if v_pc >= 0x80245938 && v_pc <= 0x8024596C { f_80245938(n); }
                        else                         if v_pc >= 0x80245974 && v_pc <= 0x802459E0 { f_80245974(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            } else {
                if v_pc < 0x80245CF4 {
                    if v_pc < 0x80245B38 {
                        if v_pc >= 0x802459EC && v_pc <= 0x80245A30 { f_802459ec(n); }
                        else                         if v_pc >= 0x80245A48 && v_pc <= 0x80245A48 { f_80245a48(n); }
                        else                         if v_pc >= 0x80245AC8 && v_pc <= 0x80245B20 { f_80245ac8(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80245B38 && v_pc <= 0x80245B38 { f_80245b38(n); }
                        else                         if v_pc >= 0x80245BB8 && v_pc <= 0x80245C40 { f_80245bb8(n); }
                        else                         if v_pc >= 0x80245C58 && v_pc <= 0x80245C70 { f_80245c58(n); }
                        else { n.on_uncompiled(); return; }
                    }
                } else {
                    if v_pc < 0x80245EA4 {
                        if v_pc >= 0x80245CF4 && v_pc <= 0x80245D9C { f_80245cf4(n); }
                        else                         if v_pc >= 0x80245DA4 && v_pc <= 0x80245E1C { f_80245da4(n); }
                        else                         if v_pc >= 0x80245E24 && v_pc <= 0x80245E9C { f_80245e24(n); }
                        else { n.on_uncompiled(); return; }
                    } else {
                        if v_pc >= 0x80245EA4 && v_pc <= 0x80245F20 { f_80245ea4(n); }
                        else                         if v_pc >= 0x80245F28 && v_pc <= 0x80245F5C { f_80245f28(n); }
                        else                         if v_pc >= 0x80245F60 && v_pc <= 0x80245FC0 { f_80245f60(n); }
                        else                         if v_pc >= 0x80245FD4 && v_pc <= 0x80245FFC { f_80245fd4(n); }
                        else { n.on_uncompiled(); return; }
                    }
                }
            }
        }
        if n.cycles >= n.next_event || n.irq_check || n.halted { return; }
        let nxt = n.pc;
        if nxt < 0x802447C0 || nxt > 0x80245FFC { return; }
    }
}

pub fn f_802447c0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802447C0 => {
                cyc += 4;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF88)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.r[31] = 0xFFFFFFFF802447D0u64;
                n.cycles = cyc; n.pc = 0x802D4020; return;
            }
            0x802447D0 => {
                cyc += 5;
                n.r[14] = 0xFF0000u64;
                n.r[14] = n.r[14] | 0xB000u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x74), 0u32);
                cur_pc = 0x802447E0;
            }
            0x802447E0 => {
                cyc += 6;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[25] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802447F8u64;
                n.r[5] = ((n.r[24] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4250; return;
            }
            0x802447F8 => {
                cyc += 8;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x74)) as i32 as i64 as u64;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x68)) as i32 as i64 as u64;
                n.r[9] = ((n.r[8] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.r[1] = if n.r[9] < 0x10u64 { 1 } else { 0 };
                n.r[11] = ((n.r[10] as u32).wrapping_add(0x4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[11] as u32);
                let b_taken = n.r[1] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x74), n.r[9] as u32);
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x802447E0; return; }
                    cur_pc = 0x802447E0;
                } else {
                    cur_pc = 0x80244818;
                }
            }
            0x80244818 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244820u64;
                n.r[4] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80270AE0; return;
            }
            0x80244820 => {
                cyc += 13;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x9D0)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x200)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80240000u64;
                n.r[14] = 0xAu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[14] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4870)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x820)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[13] as u32);
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80244854u64;
                n.r[7] = 0u64;
                n.cycles = cyc; n.pc = 0x802D42B0; return;
            }
            0x80244854 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80244860u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x820)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244860(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244860 => {
                cyc += 4;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x78)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80244870 => {
                cyc += 5;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFFD8)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[4] as u32);
                n.r[31] = 0xFFFFFFFF80244884u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x802D4550; return;
            }
            0x80244884 => {
                cyc += 7;
                n.r[5] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80310000u64;
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4D98)) as i32 as i64 as u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0x4D80)) as i32 as i64 as u64;
                n.r[4] = 0x96u64;
                n.r[31] = 0xFFFFFFFF802448A0u64;
                n.r[7] = 0xC2u64;
                n.cycles = cyc; n.pc = 0x802D4560; return;
            }
            0x802448A0 => {
                cyc += 13;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xD80)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x2000)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[6] = 0xFFFFFFFF80240000u64;
                n.r[24] = 0xAu64;
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[24] as u32);
                n.r[6] = ((n.r[6] as u32).wrapping_add(0x4930)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBD0)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[15] as u32);
                n.r[5] = 0x3u64;
                n.r[31] = 0xFFFFFFFF802448D4u64;
                n.r[7] = n.r32((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D42B0; return;
            }
            0x802448D4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF802448E0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            0x802448E0 => {
                cyc += 4;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x5DAC)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    cur_pc = 0x802448FC;
                } else {
                    cur_pc = 0x802448F0;
                }
            }
            0x802448F0 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF802448FCu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xBD0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x802D4400; return;
            }
            0x802448FC => {
                cyc += 3;
                n.r[4] = 0u64;
                n.r[31] = 0xFFFFFFFF80244908u64;
                n.r[5] = 0u64;
                n.cycles = cyc; n.pc = 0x802D46E0; return;
            }
            0x80244908 => {
                cyc += 2;
                if cyc < n.next_event { cyc = n.next_event; }
                n.cycles = cyc; n.pc = 0x80244908; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244910(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244910 => {
                cyc += 8;
                n.r[31] = n.r32((n.r[29] as u32).wrapping_add(0x1C)) as i32 as i64 as u64;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0x28)) as i32 as i64 as u64;
                let j_tgt = n.r[31] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80244930 => {
                cyc += 7;
                n.r[29] = ((n.r[29] as u32).wrapping_add(0xFFFFFF98)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x34), n.r[31] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x68), n.r[4] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x30), n.r[18] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x2C), n.r[17] as u32);
                n.r[31] = 0xFFFFFFFF8024494Cu64;
                n.w32((n.r[29] as u32).wrapping_add(0x28), n.r[16] as u32);
                n.cycles = cyc; n.pc = 0x80255AD0; return;
            }
            0x8024494C => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), 0u64 as u8);
                cur_pc = 0x80244954;
            }
            0x80244954 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244968u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80244968 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244980u64;
                n.r[17] = n.r[2];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80244980 => {
                cyc += 6;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7B90)) as i32 as i64 as u64;
                n.r[6] = n.r[16];
                n.r[31] = 0xFFFFFFFF80244998u64;
                n.r[5] = n.r[17];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244998(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244998 => {
                cyc += 12;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA0), n.r[14] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4AA4), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[24] as u32);
                let b_taken = n.r[24] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244AFC; return;
                } else {
                    cur_pc = 0x802449C8;
                }
            }
            0x802449C8 => {
                cyc += 3;
                n.r[1] = if n.r[24] < 0x2u64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802449D8;
                } else {
                    cur_pc = 0x802449D4;
                }
            }
            0x802449D4 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x40000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244AFC; return;
                } else {
                    cur_pc = 0x802449DC;
                }
            }
            0x802449D8 => {
                cyc += 2;
                n.r[1] = 0x40000u64;
                cur_pc = 0x802449DC;
            }
            0x802449DC => {
                cyc += 3;
                n.r[1] = if n.r[24] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = 0x40000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244A78; return;
                } else {
                    cur_pc = 0x802449E8;
                }
            }
            0x802449E8 => {
                cyc += 4;
                n.r[1] = n.r[1] | 0x1u64;
                n.r[1] = if n.r[24] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802449FC;
                } else {
                    cur_pc = 0x802449F8;
                }
            }
            0x802449F8 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x200000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244A78; return;
                } else {
                    cur_pc = 0x80244A00;
                }
            }
            0x802449FC => {
                cyc += 2;
                n.r[1] = 0x200000u64;
                cur_pc = 0x80244A00;
            }
            0x80244A00 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244A0C; return;
                } else {
                    cur_pc = 0x80244A08;
                }
            }
            0x80244A08 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x400000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244DF0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244A10; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244a0c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244A0C => {
                cyc += 2;
                n.r[1] = 0x400000u64;
                cur_pc = 0x80244A10;
            }
            0x80244A10 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244A1C;
                } else {
                    cur_pc = 0x80244A18;
                }
            }
            0x80244A18 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x1000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246E8C; return;
                } else {
                    cur_pc = 0x80244A20;
                }
            }
            0x80244A1C => {
                cyc += 2;
                n.r[1] = 0x1000000u64;
                cur_pc = 0x80244A20;
            }
            0x80244A20 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244A2C;
                } else {
                    cur_pc = 0x80244A28;
                }
            }
            0x80244A28 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x2000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246F54; return;
                } else {
                    cur_pc = 0x80244A30;
                }
            }
            0x80244A2C => {
                cyc += 2;
                n.r[1] = 0x2000000u64;
                cur_pc = 0x80244A30;
            }
            0x80244A30 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244A3C;
                } else {
                    cur_pc = 0x80244A38;
                }
            }
            0x80244A38 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x4000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245410; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244A40; return;
                }
            }
            0x80244A3C => {
                cyc += 2;
                n.r[1] = 0x4000000u64;
                n.cycles = cyc; n.pc = 0x80244A40; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244a40(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244A40 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244A4C;
                } else {
                    cur_pc = 0x80244A48;
                }
            }
            0x80244A48 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x8000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244FF8; return;
                } else {
                    cur_pc = 0x80244A50;
                }
            }
            0x80244A4C => {
                cyc += 2;
                n.r[1] = 0x8000000u64;
                cur_pc = 0x80244A50;
            }
            0x80244A50 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244A5C;
                } else {
                    cur_pc = 0x80244A58;
                }
            }
            0x80244A58 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                n.r[1] = 0x40000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245394; return;
                } else {
                    cur_pc = 0x80244A60;
                }
            }
            0x80244A5C => {
                cyc += 2;
                n.r[1] = 0x40000000u64;
                cur_pc = 0x80244A60;
            }
            0x80244A60 => {
                cyc += 2;
                let b_taken = n.r[24] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244A70;
                } else {
                    cur_pc = 0x80244A68;
                }
            }
            0x80244A68 => {
                cyc += 2;
                let b_taken = n.r[25] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246D60; return;
                } else {
                    cur_pc = 0x80244A70;
                }
            }
            0x80244A70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244A78;
                }
            }
            0x80244A78 => {
                cyc += 5;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0x4u64;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244A90; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244A8C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244a8c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244A8C => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x10u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245384; return;
                } else {
                    cur_pc = 0x80244A94;
                }
            }
            0x80244A90 => {
                cyc += 2;
                n.r[1] = 0x10u64;
                cur_pc = 0x80244A94;
            }
            0x80244A94 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244AA0;
                } else {
                    cur_pc = 0x80244A9C;
                }
            }
            0x80244A9C => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246DC8; return;
                } else {
                    cur_pc = 0x80244AA4;
                }
            }
            0x80244AA0 => {
                cyc += 2;
                n.r[1] = 0x400u64;
                cur_pc = 0x80244AA4;
            }
            0x80244AA4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244AB0;
                } else {
                    cur_pc = 0x80244AAC;
                }
            }
            0x80244AAC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802453BC; return;
                } else {
                    cur_pc = 0x80244AB4;
                }
            }
            0x80244AB0 => {
                cyc += 2;
                n.r[1] = 0x800u64;
                cur_pc = 0x80244AB4;
            }
            0x80244AB4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244AC0; return;
                } else {
                    cur_pc = 0x80244ABC;
                }
            }
            0x80244ABC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244D3C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244AC4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244ac0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244AC0 => {
                cyc += 2;
                n.r[1] = 0x1000u64;
                cur_pc = 0x80244AC4;
            }
            0x80244AC4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244AD0;
                } else {
                    cur_pc = 0x80244ACC;
                }
            }
            0x80244ACC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x8000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246DFC; return;
                } else {
                    cur_pc = 0x80244AD4;
                }
            }
            0x80244AD0 => {
                cyc += 2;
                n.r[1] = 0x8000u64;
                cur_pc = 0x80244AD4;
            }
            0x80244AD4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244AE0;
                } else {
                    cur_pc = 0x80244ADC;
                }
            }
            0x80244ADC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                n.r[1] = 0x40000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245364; return;
                } else {
                    cur_pc = 0x80244AE4;
                }
            }
            0x80244AE0 => {
                cyc += 2;
                n.r[1] = 0x40000u64;
                cur_pc = 0x80244AE4;
            }
            0x80244AE4 => {
                cyc += 2;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244AF4;
                } else {
                    cur_pc = 0x80244AEC;
                }
            }
            0x80244AEC => {
                cyc += 2;
                let b_taken = n.r[9] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244FC0; return;
                } else {
                    cur_pc = 0x80244AF4;
                }
            }
            0x80244AF4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244AFC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244afc(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244AFC => {
                cyc += 4;
                n.r[10] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x10000u64;
                if b_taken {
                    cur_pc = 0x80244B1C;
                } else {
                    cur_pc = 0x80244B0C;
                }
            }
            0x80244B0C => {
                cyc += 4;
                n.r[1] = n.r[1] | 0x1u64;
                n.r[1] = if n.r[11] < n.r[1] { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244B94; return;
                } else {
                    cur_pc = 0x80244B1C;
                }
            }
            0x80244B1C => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x40000u64;
                if b_taken {
                    cur_pc = 0x80244B2C;
                } else {
                    cur_pc = 0x80244B24;
                }
            }
            0x80244B24 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246CB0; return;
                } else {
                    cur_pc = 0x80244B2C;
                }
            }
            0x80244B2C => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x400000u64;
                if b_taken {
                    cur_pc = 0x80244B3C;
                } else {
                    cur_pc = 0x80244B34;
                }
            }
            0x80244B34 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FAC; return;
                } else {
                    cur_pc = 0x80244B3C;
                }
            }
            0x80244B3C => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x8000000u64;
                if b_taken {
                    cur_pc = 0x80244B4C;
                } else {
                    cur_pc = 0x80244B44;
                }
            }
            0x80244B44 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245EE8; return;
                } else {
                    cur_pc = 0x80244B4C;
                }
            }
            0x80244B4C => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x10000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244B5C; return;
                } else {
                    cur_pc = 0x80244B54;
                }
            }
            0x80244B54 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244DC0; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244B5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244b5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244B5C => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x20000000u64;
                if b_taken {
                    cur_pc = 0x80244B6C;
                } else {
                    cur_pc = 0x80244B64;
                }
            }
            0x80244B64 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246C2C; return;
                } else {
                    cur_pc = 0x80244B6C;
                }
            }
            0x80244B6C => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x40000000u64;
                if b_taken {
                    cur_pc = 0x80244B78;
                } else {
                    cur_pc = 0x80244B74;
                }
            }
            0x80244B74 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245E50; return;
                } else {
                    cur_pc = 0x80244B7C;
                }
            }
            0x80244B78 => {
                cyc += 2;
                n.r[1] = 0x1u64;
                cur_pc = 0x80244B7C;
            }
            0x80244B7C => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x80244B8C;
                } else {
                    cur_pc = 0x80244B84;
                }
            }
            0x80244B84 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244D0C; return;
                } else {
                    cur_pc = 0x80244B8C;
                }
            }
            0x80244B8C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244B94;
                }
            }
            0x80244B94 => {
                cyc += 4;
                n.r[12] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[13] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = if n.r[13] < 0x101u64 { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244BAC; return;
                } else {
                    cur_pc = 0x80244BA4;
                }
            }
            0x80244BA4 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244BF4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244BAC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244bac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244BAC => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x800u64;
                if b_taken {
                    cur_pc = 0x80244BBC;
                } else {
                    cur_pc = 0x80244BB4;
                }
            }
            0x80244BB4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245DD8; return;
                } else {
                    cur_pc = 0x80244BBC;
                }
            }
            0x80244BBC => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x2000u64;
                if b_taken {
                    cur_pc = 0x80244BCC;
                } else {
                    cur_pc = 0x80244BC4;
                }
            }
            0x80244BC4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245448; return;
                } else {
                    cur_pc = 0x80244BCC;
                }
            }
            0x80244BCC => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    cur_pc = 0x80244BDC;
                } else {
                    cur_pc = 0x80244BD4;
                }
            }
            0x80244BD4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245190; return;
                } else {
                    cur_pc = 0x80244BDC;
                }
            }
            0x80244BDC => {
                cyc += 2;
                let b_taken = n.r[12] != 0u64;
                n.r[1] = 0x10000u64;
                if b_taken {
                    cur_pc = 0x80244BEC;
                } else {
                    cur_pc = 0x80244BE4;
                }
            }
            0x80244BE4 => {
                cyc += 2;
                let b_taken = n.r[13] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244D7C; return;
                } else {
                    cur_pc = 0x80244BEC;
                }
            }
            0x80244BEC => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244BF4;
                }
            }
            0x80244BF4 => {
                cyc += 4;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = if n.r[15] < 0x41u64 { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244C0C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244C04; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244c04(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244C04 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    cur_pc = 0x80244C34;
                } else {
                    cur_pc = 0x80244C0C;
                }
            }
            0x80244C0C => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x80u64;
                if b_taken {
                    cur_pc = 0x80244C1C;
                } else {
                    cur_pc = 0x80244C14;
                }
            }
            0x80244C14 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245900; return;
                } else {
                    cur_pc = 0x80244C1C;
                }
            }
            0x80244C1C => {
                cyc += 2;
                let b_taken = n.r[14] != 0u64;
                n.r[1] = 0x100u64;
                if b_taken {
                    cur_pc = 0x80244C2C;
                } else {
                    cur_pc = 0x80244C24;
                }
            }
            0x80244C24 => {
                cyc += 2;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802458F0; return;
                } else {
                    cur_pc = 0x80244C2C;
                }
            }
            0x80244C2C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244C34;
                }
            }
            0x80244C34 => {
                cyc += 4;
                n.r[24] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = if n.r[25] < 0x21u64 { 1 } else { 0 };
                if b_taken {
                    cur_pc = 0x80244C4C;
                } else {
                    cur_pc = 0x80244C44;
                }
            }
            0x80244C44 => {
                cyc += 2;
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244C64; return;
                } else {
                    cur_pc = 0x80244C4C;
                }
            }
            0x80244C4C => {
                cyc += 2;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x40u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244C5C; return;
                } else {
                    cur_pc = 0x80244C54;
                }
            }
            0x80244C54 => {
                cyc += 2;
                let b_taken = n.r[25] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802469BC; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244C5C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244c5c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244C5C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244C64;
                }
            }
            0x80244C64 => {
                cyc += 9;
                n.r[9] = n.r32((n.r[29] as u32).wrapping_add(0x44)) as i32 as i64 as u64;
                n.r[8] = n.r32((n.r[29] as u32).wrapping_add(0x40)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[11] < n.r[1] { 1 } else { 0 };
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[1] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0xFFFFFFFF)) as i32 as i64 as u64;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = if n.r[11] < 0x1Fu64 { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244C88;
                }
            }
            0x80244C88 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244C90;
                }
            }
            0x80244C90 => {
                cyc += 6;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[1] as u32).wrapping_sub(0x7B88)) as i32 as i64 as u64;
                let j_tgt = n.r[11] as u32;
                n.cycles = cyc; n.pc = j_tgt; return;
            }
            0x80244CA8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244CB0u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80244CB0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244CB8u64;
                n.r[4] = 0x2u64;
                n.cycles = cyc; n.pc = 0x801EF380; return;
            }
            0x80244CB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244CC0;
                }
            }
            0x80244CC0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244CC8u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80244CC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244CD0u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801EF380; return;
            }
            0x80244CD0 => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0xFu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x60), n.r[12] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244CE8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244ce8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244CE8 => {
                cyc += 7;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x60)) as i32 as i64 as u64;
                n.r[24] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0xFu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80244CE8; return; }
                    cur_pc = 0x80244CE8;
                } else {
                    cur_pc = 0x80244D04;
                }
            }
            0x80244D04 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244D0C;
                }
            }
            0x80244D0C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244D14u64;
                n.cycles = cyc; n.pc = 0x801F6F18; return;
            }
            0x80244D14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244D1Cu64;
                n.r[4] = 0x8012u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80244D1C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244D30u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261A44; return;
            }
            0x80244D30 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244D3C;
                }
            }
            0x80244D3C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244D44u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80244D44 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244D4Cu64;
                n.cycles = cyc; n.pc = 0x8025D184; return;
            }
            0x80244D4C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244D54u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x80244D54 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0x1000000u64;
                n.r[5] = n.r[5] | 0x1u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244D6Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244d6c(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244D6C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244D74u64;
                n.r[4] = 0x8011u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80244D74 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244D7C;
                }
            }
            0x80244D7C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244D90u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261A44; return;
            }
            0x80244D90 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80244D9Cu64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x8025D184; return;
            }
            0x80244D9C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244DA4u64;
                n.cycles = cyc; n.pc = 0x801EA4B8; return;
            }
            0x80244DA4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80244DB0u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801E8DCC; return;
            }
            0x80244DB0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244DB8u64;
                n.r[4] = 0x800Au64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80244DB8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244DC0;
                }
            }
            0x80244DC0 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0x1000000u64;
                n.r[5] = n.r[5] | 0x1u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244DD8u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80244DD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244DE0u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x801E8DCC; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244de0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244DE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244DE8u64;
                n.r[4] = 0x8011u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80244DE8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244DF0;
                }
            }
            0x80244DF0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244DF8u64;
                n.cycles = cyc; n.pc = 0x802609D0; return;
            }
            0x80244DF8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244E00u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80244E00 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244E08u64;
                n.cycles = cyc; n.pc = 0x802A0700; return;
            }
            0x80244E08 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244E10u64;
                n.cycles = cyc; n.pc = 0x8025D184; return;
            }
            0x80244E10 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244E18u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x80244E18 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0x1000000u64;
                n.r[5] = n.r[5] | 0xFu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244E30u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80244E30 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244E44u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80244E44 => {
                cyc += 3;
                n.r[25] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[25] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244E60; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244E50; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244e50(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244E50 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF803A0000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x3ABF)) as u64;
                let b_taken = n.r[8] == 0u64;
                if b_taken {
                    cur_pc = 0x80244E70;
                } else {
                    cur_pc = 0x80244E60;
                }
            }
            0x80244E60 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7408), n.r[9] as u8);
                if b_taken {
                    cur_pc = 0x80244E78;
                } else {
                    cur_pc = 0x80244E70;
                }
            }
            0x80244E70 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7408), 0u64 as u8);
                cur_pc = 0x80244E78;
            }
            0x80244E78 => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x7408)) as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3ABF), 0u64 as u8);
                let b_taken = n.r[10] != 0u64;
                if b_taken {
                    cur_pc = 0x80244EB0;
                } else {
                    cur_pc = 0x80244E90;
                }
            }
            0x80244E90 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244E98u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x801E8C40; return;
            }
            0x80244E98 => {
                cyc += 6;
                n.r[12] = 0x0u64;
                n.r[13] = 0x10000000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA0), n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244EB0;
                }
            }
            0x80244EB0 => {
                cyc += 12;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE8), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE9), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0x1000000u64;
                n.r[5] = n.r[5] | 0x10u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AEA), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80244EE0u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80244EE0 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0xFFFFFFFF803A0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFC4B4)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244EF8u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244ef8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244EF8 => {
                cyc += 4;
                n.r[11] = 0xFFFFFFFF803A0000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_sub(0x3B4C)) as i32 as i64 as u64;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    cur_pc = 0x80244F14;
                } else {
                    cur_pc = 0x80244F08;
                }
            }
            0x80244F08 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[31] = 0xFFFFFFFF80244F14u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7BB0)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80244F14 => {
                cyc += 6;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[5] = 0x1000000u64;
                n.r[5] = n.r[5] | 0x6u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244F2Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80244F2C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = ((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80244F40u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80244F40 => {
                cyc += 3;
                n.r[14] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[14] != 0u64;
                if b_taken {
                    cur_pc = 0x80244F58;
                } else {
                    cur_pc = 0x80244F4C;
                }
            }
            0x80244F4C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244F54u64;
                n.cycles = cyc; n.pc = 0x80201E80; return;
            }
            0x80244F54 => {
                cyc += 2;
                n.w32((n.r[29] as u32).wrapping_add(0x5C), n.r[2] as u32);
                cur_pc = 0x80244F58;
            }
            0x80244F58 => {
                cyc += 3;
                n.r[15] = n.r32((n.r[29] as u32).wrapping_add(0x5C)) as i32 as i64 as u64;
                let b_taken = n.r[15] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80244F90; return;
                } else {
                    cur_pc = 0x80244F64;
                }
            }
            0x80244F64 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80244F78u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801EA108; return;
            }
            0x80244F78 => {
                cyc += 6;
                n.r[24] = 0x0u64;
                n.r[25] = 0x40000u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA0), n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA4), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80244F90; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80244f90(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80244F90 => {
                cyc += 12;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[8] = 0x1u64;
                n.r[1] = ((n.r[1] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5060), n.r[8] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0x0u64;
                n.r[11] = 0x4000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA4), n.r[11] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA0), n.r[10] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244FC0;
                }
            }
            0x80244FC0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244FC8u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80244FC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244FD0u64;
                n.cycles = cyc; n.pc = 0x802A0700; return;
            }
            0x80244FD0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244FD8u64;
                n.cycles = cyc; n.pc = 0x8025D184; return;
            }
            0x80244FD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244FE0u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x80244FE0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244FE8u64;
                n.r[4] = 0x4u64;
                n.cycles = cyc; n.pc = 0x801E8C40; return;
            }
            0x80244FE8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80244FF0u64;
                n.r[4] = 0x8038u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80244FF0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80244FF8;
                }
            }
            0x80244FF8 => {
                cyc += 16;
                n.r[12] = 0xFFFFFFFFFFFFFFFFu64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7414), n.r[12] as u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[13] = 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7410), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5065), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[14] = 0x0u64;
                n.r[15] = 0x2u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA4), n.r[15] as u32);
                n.w32((n.r[1] as u32).wrapping_add(0x4AA0), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF80245038u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x3ABF), 0u64 as u8);
                n.cycles = cyc; n.pc = 0x801ECE9C; return;
            }
            0x80245038 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80245040; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245040(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245040 => {
                cyc += 5;
                n.r[16] = 0xFFFFFFFF802F0000u64;
                n.r[16] = n.r32((n.r[16] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                n.r[1] = 0x1u64;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x3u64;
                if b_taken {
                    cur_pc = 0x8024506C;
                } else {
                    cur_pc = 0x80245054;
                }
            }
            0x80245054 => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x4u64;
                if b_taken {
                    cur_pc = 0x8024506C;
                } else {
                    cur_pc = 0x8024505C;
                }
            }
            0x8024505C => {
                cyc += 2;
                let b_taken = n.r[16] == n.r[1];
                n.r[1] = 0x6u64;
                if b_taken {
                    cur_pc = 0x8024506C;
                } else {
                    cur_pc = 0x80245064;
                }
            }
            0x80245064 => {
                cyc += 2;
                let b_taken = n.r[16] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802450F4; return;
                } else {
                    cur_pc = 0x8024506C;
                }
            }
            0x8024506C => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[24] != 0u64;
                n.r[1] = 0x2u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802450F4; return;
                } else {
                    cur_pc = 0x80245084;
                }
            }
            0x80245084 => {
                cyc += 2;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802450F4; return;
                } else {
                    cur_pc = 0x8024508C;
                }
            }
            0x8024508C => {
                cyc += 6;
                n.r[8] = 0x10000u64;
                n.r[9] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF802450A4u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[9] as u32);
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x802450A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802450ACu64;
                n.r[4] = 0x7u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x802450AC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4AC4)) as i32 as i64 as u64;
                n.r[10] = n.r[4] & 0x3u64;
                n.r[31] = 0xFFFFFFFF802450C0u64;
                n.r[4] = n.r[10];
                n.cycles = cyc; n.pc = 0x80201240; return;
            }
            0x802450C0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802450C8u64;
                n.r[4] = 0x8035u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802450c8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802450C8 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4AC4)) as i32 as i64 as u64;
                n.r[11] = n.r[4] & 0x3u64;
                n.r[31] = 0xFFFFFFFF802450DCu64;
                n.r[4] = n.r[11];
                n.cycles = cyc; n.pc = 0x801E8C40; return;
            }
            0x802450DC => {
                cyc += 6;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AC4)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AC4), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x802450F4;
                }
            }
            0x802450F4 => {
                cyc += 8;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7414), n.r[15] as u32);
                n.r[1] = 0x9u64;
                let b_taken = n.r[15] != n.r[1];
                n.r[1] = 0xFFFFFFFF802F0000u64;
                if b_taken {
                    cur_pc = 0x80245124;
                } else {
                    cur_pc = 0x80245114;
                }
            }
            0x80245114 => {
                cyc += 4;
                n.w32((n.r[1] as u32).wrapping_sub(0x7414), 0u32);
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7410), 0u64 as u8);
                if b_taken {
                    cur_pc = 0x80245138;
                } else {
                    cur_pc = 0x80245124;
                }
            }
            0x80245124 => {
                cyc += 6;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x7410)) as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r[24] ^ 0x1u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7410), n.r[25] as u8);
                cur_pc = 0x80245138;
            }
            0x80245138 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF80245144u64;
                n.w16((n.r[1] as u32).wrapping_sub(0x3560), 0u64 as u16);
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80245144 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024514Cu64;
                n.cycles = cyc; n.pc = 0x8025D184; return;
            }
            0x8024514C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245154u64;
                n.cycles = cyc; n.pc = 0x80295E50; return;
            }
            0x80245154 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245168u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8025B9D0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245168(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245168 => {
                cyc += 4;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_sub(0x7414)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                if b_taken {
                    cur_pc = 0x80245180;
                } else {
                    cur_pc = 0x80245178;
                }
            }
            0x80245178 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245180u64;
                n.cycles = cyc; n.pc = 0x8029A130; return;
            }
            0x80245180 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245188u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80245188 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245190;
                }
            }
            0x80245190 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[9] == n.r[10];
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x802451B4;
                } else {
                    cur_pc = 0x802451A8;
                }
            }
            0x802451A8 => {
                cyc += 4;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE9), n.r[10] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE8), n.r[10] as u8);
                cur_pc = 0x802451B4;
            }
            0x802451B4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802451BCu64;
                n.cycles = cyc; n.pc = 0x8028B3E0; return;
            }
            0x802451BC => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF802F0000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802451D0u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7BD4)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802451D0 => {
                cyc += 5;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_add(0x4AEA)) as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802451E4u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE8), n.r[11] as u8);
                n.cycles = cyc; n.pc = 0x801ECE9C; return;
            }
            0x802451E4 => {
                cyc += 4;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_add(0x5065)) as u64;
                let b_taken = n.r[12] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245248; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802451F4; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802451f4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802451F4 => {
                cyc += 9;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5065), n.r[13] as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A87), 0u64 as u8);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x43D5), 0u64 as u8);
                n.r[31] = 0xFFFFFFFF80245218u64;
                n.r[4] = 0x8u64;
                n.cycles = cyc; n.pc = 0x801FE018; return;
            }
            0x80245218 => {
                cyc += 12;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[14] as u32) << 8) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AF8)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7BF8)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7424), n.r[24] as u32);
                n.r[31] = 0xFFFFFFFF80245248u64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80245248 => {
                cyc += 14;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[25] as u32) << 8) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF803A0000u64;
                n.r[10] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x35A0), 0u64 as u8);
                n.r[13] = n.r8((n.r[12] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[13] as i64) <= 0;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802452A0; return;
                } else {
                    cur_pc = 0x80245280;
                }
            }
            0x80245280 => {
                cyc += 6;
                n.r[14] = ((n.r[8] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[14] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[24] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802452A0; return;
                } else {
                    cur_pc = 0x80245298;
                }
            }
            0x80245298 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802452A4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802452A0; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802452a0(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802452A0 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x802452A4;
            }
            0x802452A4 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245330; return;
                } else {
                    cur_pc = 0x802452AC;
                }
            }
            0x802452AC => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = if (n.r[25] as i64) < (43i64) { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                n.r[1] = if (n.r[25] as i64) < (46i64) { 1 } else { 0 };
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245330; return;
                } else {
                    cur_pc = 0x802452C0;
                }
            }
            0x802452C0 => {
                cyc += 2;
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245330; return;
                } else {
                    cur_pc = 0x802452C8;
                }
            }
            0x802452C8 => {
                cyc += 10;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[12] = ((n.r[10] as u32) << 8) as i32 as i64 as u64;
                n.r[13] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r8((n.r[9] as u32).wrapping_add(0x19)) as u64;
                let b_taken = (n.r[14] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x80245310;
                } else {
                    cur_pc = 0x802452F0;
                }
            }
            0x802452F0 => {
                cyc += 6;
                n.r[11] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[15] as u32).wrapping_add(0x19)) as u64;
                n.r[1] = if (n.r[24] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x80245310;
                } else {
                    cur_pc = 0x80245308;
                }
            }
            0x80245308 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80245314;
                } else {
                    cur_pc = 0x80245310;
                }
            }
            0x80245310 => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80245314;
            }
            0x80245314 => {
                cyc += 2;
                let b_taken = n.r[16] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245330; return;
                } else {
                    cur_pc = 0x8024531C;
                }
            }
            0x8024531C => {
                cyc += 6;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[13] = ((n.r[10] as u32).wrapping_add(0x1)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7424), n.r[13] as u32);
                n.cycles = cyc; n.pc = 0x80245330; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245330(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245330 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245338u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80245338 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245340u64;
                n.cycles = cyc; n.pc = 0x801ECC8C; return;
            }
            0x80245340 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245348u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x80245348 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245350u64;
                n.cycles = cyc; n.pc = 0x802A0700; return;
            }
            0x80245350 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[31] = 0xFFFFFFFF8024535Cu64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x801F8530; return;
            }
            0x8024535C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245364;
                }
            }
            0x80245364 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245378u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261A44; return;
            }
            0x80245378 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), n.r[2] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245384;
                }
            }
            0x80245384 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024538Cu64;
                n.r[4] = 0x8013u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x8024538C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80245394; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245394(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245394 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024539Cu64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x8024539C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802453A4u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x802453A4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802453ACu64;
                n.cycles = cyc; n.pc = 0x8025D184; return;
            }
            0x802453AC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802453B4u64;
                n.r[4] = 0x8059u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x802453B4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x802453BC;
                }
            }
            0x802453BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802453C4u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x802453C4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802453CCu64;
                n.r[4] = 0x3u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x802453CC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF802453D8u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801E8C40; return;
            }
            0x802453D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802453E0u64;
                n.cycles = cyc; n.pc = 0x8025D184; return;
            }
            0x802453E0 => {
                cyc += 10;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x57D0), n.r[14] as u32);
                n.r[1] = 0xFFFFFFFF80220000u64;
                n.r[4] = 0x8016u64;
                n.r[31] = 0xFFFFFFFF80245408u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x57CC), n.r[15] as u32);
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245408(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245408 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245410;
                }
            }
            0x80245410 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[31] = 0xFFFFFFFF80245420u64;
                n.r[5] = 0x1u64;
                n.cycles = cyc; n.pc = 0x801E8EB8; return;
            }
            0x80245420 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245428u64;
                n.cycles = cyc; n.pc = 0x801F8228; return;
            }
            0x80245428 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245430u64;
                n.r[4] = 0x8016u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80245430 => {
                cyc += 6;
                n.r[12] = 0x400u64;
                n.r[13] = 0x0u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A98), n.r[12] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A9C), n.r[13] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245448;
                }
            }
            0x80245448 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245450u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80245450 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[25] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802454BC; return;
                } else {
                    cur_pc = 0x8024547C;
                }
            }
            0x8024547C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245484u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80245484 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245498u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            0x80245498 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802454ACu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802454ac(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802454AC => {
                cyc += 4;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[8] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x802454BC;
                }
            }
            0x802454BC => {
                cyc += 12;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = 0xFFFFFFFF802F0000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[10] = ((n.r[24] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[15] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[15] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r8((n.r[13] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[9] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x8024550C;
                } else {
                    cur_pc = 0x802454EC;
                }
            }
            0x802454EC => {
                cyc += 6;
                n.r[25] = ((n.r[10] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[11] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[8] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x8024550C;
                } else {
                    cur_pc = 0x80245504;
                }
            }
            0x80245504 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x80245510;
                } else {
                    cur_pc = 0x8024550C;
                }
            }
            0x8024550C => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x80245510;
            }
            0x80245510 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    cur_pc = 0x8024552C;
                } else {
                    cur_pc = 0x80245518;
                }
            }
            0x80245518 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF803A0000u64;
                n.r[31] = 0xFFFFFFFF80245524u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFC4B8)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80245524 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    cur_pc = 0x80245534;
                } else {
                    cur_pc = 0x8024552C;
                }
            }
            0x8024552C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245534u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            0x80245534 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245548u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245548(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245548 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA80)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024555Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            0x8024555C => {
                cyc += 6;
                n.r[24] = 0x0u64;
                n.r[25] = 0x4u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA0), n.r[24] as u32);
                let b_taken = 0u64 == 0u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4AA4), n.r[25] as u32);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245574;
                }
            }
            0x80245574 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[10] as u32);
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x8024559C;
                } else {
                    cur_pc = 0x80245590;
                }
            }
            0x80245590 => {
                cyc += 3;
                n.r[1] = 0x100u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802455E8; return;
                } else {
                    cur_pc = 0x8024559C;
                }
            }
            0x8024559C => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x2000u64;
                if b_taken {
                    cur_pc = 0x802455A8;
                } else {
                    cur_pc = 0x802455A4;
                }
            }
            0x802455A4 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x10u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802455F8; return;
                } else {
                    cur_pc = 0x802455AC;
                }
            }
            0x802455A8 => {
                cyc += 2;
                n.r[1] = 0x10u64;
                cur_pc = 0x802455AC;
            }
            0x802455AC => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x802455B4;
                }
            }
            0x802455B4 => {
                cyc += 2;
                let b_taken = n.r[11] != 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x802455BC;
                }
            }
            0x802455BC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802455C4u64;
                n.cycles = cyc; n.pc = 0x8026101C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802455c4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802455C4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802455D8u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261E9C; return;
            }
            0x802455D8 => {
                cyc += 4;
                n.r[15] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), n.r[15] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x802455E8;
                }
            }
            0x802455E8 => {
                cyc += 4;
                n.r[13] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[13] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x802455F8;
                }
            }
            0x802455F8 => {
                cyc += 11;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[14] = ((n.r[9] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[12] == n.r[1];
                if b_taken {
                    cur_pc = 0x80245640;
                } else {
                    cur_pc = 0x80245624;
                }
            }
            0x80245624 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245638u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261A44; return;
            }
            0x80245638 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), n.r[2] as u8);
                cur_pc = 0x80245640;
            }
            0x80245640 => {
                cyc += 5;
                n.r[8] = 0x1u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), n.r[8] as u8);
                n.r[31] = 0xFFFFFFFF80245654u64;
                n.r[4] = 0x52u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245654(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245654 => {
                cyc += 8;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x742C)) as u64;
                n.r[16] = if n.r[2] < 0x1u64 { 1 } else { 0 };
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r[24] & n.r[16];
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), n.r[25] as u8);
                n.r[31] = 0xFFFFFFFF80245674u64;
                n.r[4] = 0x56u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x80245674 => {
                cyc += 18;
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_sub(0x742C)) as u64;
                n.r[16] = if n.r[2] < 0x1u64 { 1 } else { 0 };
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[13] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_add(0x4AF0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[14] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r[10] & n.r[16];
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), n.r[11] as u8);
                n.r[8] = ((n.r[14] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8((n.r[8] as u32).wrapping_add(0x18)) as u64;
                let b_taken = (n.r[24] as i64) <= 0;
                if b_taken {
                    cur_pc = 0x802456DC;
                } else {
                    cur_pc = 0x802456BC;
                }
            }
            0x802456BC => {
                cyc += 6;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8((n.r[10] as u32).wrapping_add(0x18)) as u64;
                n.r[1] = if (n.r[11] as i64) < (6i64) { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                if b_taken {
                    cur_pc = 0x802456DC;
                } else {
                    cur_pc = 0x802456D4;
                }
            }
            0x802456D4 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.r[16] = 0x1u64;
                if b_taken {
                    cur_pc = 0x802456E0;
                } else {
                    cur_pc = 0x802456DC;
                }
            }
            0x802456DC => {
                cyc += 2;
                n.r[16] = 0u64;
                cur_pc = 0x802456E0;
            }
            0x802456E0 => {
                cyc += 2;
                let b_taken = n.r[16] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245738; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802456E8; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802456e8(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802456E8 => {
                cyc += 11;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[1] = 0x1u64;
                n.r[14] = ((n.r[15] as u32) << 4) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x706C)) as u64;
                let b_taken = n.r[8] != n.r[1];
                if b_taken {
                    cur_pc = 0x80245738;
                } else {
                    cur_pc = 0x80245714;
                }
            }
            0x80245714 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024571Cu64;
                n.r[4] = 0x55u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x8024571C => {
                cyc += 7;
                n.r[24] = 0xFFFFFFFF802F0000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x742C)) as u64;
                n.r[16] = if n.r[2] < 0x1u64 { 1 } else { 0 };
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[13] = n.r[24] & n.r[16];
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), n.r[13] as u8);
                if b_taken {
                    cur_pc = 0x80245758;
                } else {
                    cur_pc = 0x80245738;
                }
            }
            0x80245738 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245740u64;
                n.r[4] = 0x57u64;
                n.cycles = cyc; n.pc = 0x8026AD30; return;
            }
            0x80245740 => {
                cyc += 7;
                n.r[9] = 0xFFFFFFFF802F0000u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x742C)) as u64;
                n.r[16] = if n.r[2] < 0x1u64 { 1 } else { 0 };
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r[9] & n.r[16];
                n.w8((n.r[1] as u32).wrapping_sub(0x742C), n.r[25] as u8);
                cur_pc = 0x80245758;
            }
            0x80245758 => {
                cyc += 9;
                n.r[12] = 0xFFFFFFFF802F0000u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x742C)) as u64;
                n.r[1] = 0xFFFFFFFF802F0000u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[16] = if n.r[12] < 0x1u64 { 1 } else { 0 };
                n.w8((n.r[1] as u32).wrapping_sub(0x7428), n.r[16] as u8);
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C0C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF8024577Cu64;
                n.r[5] = n.r[12];
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_8024577c(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x8024577C => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80310000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x56C0)) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w32((n.r[1] as u32).wrapping_add(0x4A58), n.r[10] as u32);
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80245798u64;
                n.w32((n.r[1] as u32).wrapping_sub(0x7F9C), 0u32);
                n.cycles = cyc; n.pc = 0x8025BB38; return;
            }
            0x80245798 => {
                cyc += 21;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_sub(0x1585)) as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1586)) as u64;
                n.r[15] = n.r16((n.r[15] as u32).wrapping_sub(0x1584)) as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x1587)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x1588)) as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x158C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x1590)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C24)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[8] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[14] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[15] as u32);
                n.r[31] = 0xFFFFFFFF802457ECu64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[11] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802457ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802457EC => {
                cyc += 21;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[9] = 0xFFFFFFFF80370000u64;
                n.r[25] = 0xFFFFFFFF80370000u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_sub(0x1595)) as u64;
                n.r[9] = n.r8((n.r[9] as u32).wrapping_sub(0x1596)) as u64;
                n.r[13] = n.r16((n.r[13] as u32).wrapping_sub(0x1594)) as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x1597)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x1598)) as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x159C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x15A0)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7C6C)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[25] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[9] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[13] as u32);
                n.r[31] = 0xFFFFFFFF80245840u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[24] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x80245840 => {
                cyc += 21;
                n.r[12] = 0xFFFFFFFF80370000u64;
                n.r[10] = 0xFFFFFFFF80370000u64;
                n.r[11] = 0xFFFFFFFF80370000u64;
                n.r[15] = 0xFFFFFFFF80370000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_sub(0x1575)) as u64;
                n.r[11] = n.r8((n.r[11] as u32).wrapping_sub(0x1576)) as u64;
                n.r[10] = n.r16((n.r[10] as u32).wrapping_sub(0x1574)) as u64;
                n.r[12] = n.r8((n.r[12] as u32).wrapping_sub(0x1577)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x1578)) as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x157C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x1580)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7CB4)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[15] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[11] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[10] as u32);
                n.r[31] = 0xFFFFFFFF80245894u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[12] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245894(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245894 => {
                cyc += 21;
                n.r[14] = 0xFFFFFFFF80370000u64;
                n.r[8] = 0xFFFFFFFF80370000u64;
                n.r[24] = 0xFFFFFFFF80370000u64;
                n.r[13] = 0xFFFFFFFF80370000u64;
                n.r[13] = n.r8((n.r[13] as u32).wrapping_sub(0x1565)) as u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_sub(0x1566)) as u64;
                n.r[8] = n.r16((n.r[8] as u32).wrapping_sub(0x1564)) as u64;
                n.r[14] = n.r8((n.r[14] as u32).wrapping_sub(0x1567)) as u64;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[6] = 0xFFFFFFFF80370000u64;
                n.r[7] = 0xFFFFFFFF80370000u64;
                n.r[7] = n.r8((n.r[7] as u32).wrapping_sub(0x1568)) as u64;
                n.r[6] = n.r32((n.r[6] as u32).wrapping_sub(0x156C)) as i32 as i64 as u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_sub(0x1570)) as i32 as i64 as u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7CFC)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x1C), n.r[13] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x18), n.r[24] as u32);
                n.w32((n.r[29] as u32).wrapping_add(0x14), n.r[8] as u32);
                n.r[31] = 0xFFFFFFFF802458E8u64;
                n.w32((n.r[29] as u32).wrapping_add(0x10), n.r[14] as u32);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802458E8 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x802458F0;
                }
            }
            0x802458F0 => {
                cyc += 4;
                n.r[9] = 0x1u64;
                n.r[1] = 0xFFFFFFFF80360000u64;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4412), n.r[9] as u8);
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245900;
                }
            }
            0x80245900 => {
                cyc += 8;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), 0u64 as u8);
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[12] as u32);
                let b_taken = n.r[12] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[13] as u32);
                if b_taken {
                    cur_pc = 0x80245928;
                } else {
                    cur_pc = 0x80245920;
                }
            }
            0x80245920 => {
                cyc += 3;
                n.r[1] = 0x4000u64;
                let b_taken = n.r[13] == n.r[1];
                n.r[1] = 0x400u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245998; return;
                } else {
                    cur_pc = 0x8024592C;
                }
            }
            0x80245928 => {
                cyc += 2;
                n.r[1] = 0x400u64;
                cur_pc = 0x8024592C;
            }
            0x8024592C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245938; return;
                } else {
                    cur_pc = 0x80245934;
                }
            }
            0x80245934 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x1000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802459A8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x8024593C; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245938(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245938 => {
                cyc += 2;
                n.r[1] = 0x1000u64;
                cur_pc = 0x8024593C;
            }
            0x8024593C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80245948;
                } else {
                    cur_pc = 0x80245944;
                }
            }
            0x80245944 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245974; return;
                } else {
                    cur_pc = 0x8024594C;
                }
            }
            0x80245948 => {
                cyc += 2;
                n.r[1] = 0x800000u64;
                cur_pc = 0x8024594C;
            }
            0x8024594C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x80245958;
                } else {
                    cur_pc = 0x80245954;
                }
            }
            0x80245954 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                n.r[1] = 0x1000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802459A8; return;
                } else {
                    cur_pc = 0x8024595C;
                }
            }
            0x80245958 => {
                cyc += 2;
                n.r[1] = 0x1000000u64;
                cur_pc = 0x8024595C;
            }
            0x8024595C => {
                cyc += 2;
                let b_taken = n.r[12] != n.r[1];
                if b_taken {
                    cur_pc = 0x8024596C;
                } else {
                    cur_pc = 0x80245964;
                }
            }
            0x80245964 => {
                cyc += 2;
                let b_taken = n.r[13] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802459A8; return;
                } else {
                    cur_pc = 0x8024596C;
                }
            }
            0x8024596C => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802459D8; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80245974; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245974(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245974 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF8024597Cu64;
                n.cycles = cyc; n.pc = 0x8028B3E0; return;
            }
            0x8024597C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[5] = 0xFFFFFFFF80360000u64;
                n.r[5] = n.r32((n.r[5] as u32).wrapping_add(0x4A9C)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245990u64;
                n.r[4] = n.r32((n.r[4] as u32).wrapping_add(0x4A98)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80261A44; return;
            }
            0x80245990 => {
                cyc += 3;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A70), n.r[2] as u8);
                cur_pc = 0x80245998;
            }
            0x80245998 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802459A0u64;
                n.cycles = cyc; n.pc = 0x80285814; return;
            }
            0x802459A0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                n.w8((n.r[29] as u32).wrapping_add(0x5B), n.r[2] as u8);
                if b_taken {
                    cur_pc = 0x802459D8;
                } else {
                    cur_pc = 0x802459A8;
                }
            }
            0x802459A8 => {
                cyc += 6;
                n.r[25] = 0xFFFFFFFF80360000u64;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4AE9)) as u64;
                n.r[25] = n.r8((n.r[25] as u32).wrapping_add(0x4AE8)) as u64;
                let b_taken = n.r[25] == n.r[10];
                n.r[1] = 0xFFFFFFFF80360000u64;
                if b_taken {
                    cur_pc = 0x802459D8;
                } else {
                    cur_pc = 0x802459C0;
                }
            }
            0x802459C0 => {
                cyc += 4;
                n.r[4] = 0xFFFFFFFF80300000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x7D44)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF802459D0u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4AE9), n.r[25] as u8);
                n.cycles = cyc; n.pc = 0x8029A7E4; return;
            }
            0x802459D0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802459D8u64;
                n.cycles = cyc; n.pc = 0x80285814; return;
            }
            0x802459D8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF802459E0u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x802459E0 => {
                cyc += 3;
                n.r[11] = n.r8((n.r[29] as u32).wrapping_add(0x5B)) as u64;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245A1C; return;
                } else {
                    n.cycles = cyc; n.pc = 0x802459EC; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_802459ec(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x802459EC => {
                cyc += 12;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = n.r32((n.r[15] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r8((n.r[24] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[14] = ((n.r[15] as u32) << 8) as i32 as i64 as u64;
                n.r[8] = n.r[14] | 0xDu64;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[9] = ((n.r[24] as u32) << 16) as i32 as i64 as u64;
                n.r[5] = n.r[8] | n.r[9];
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9EF8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245A1Cu64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D47C0; return;
            }
            0x80245A1C => {
                cyc += 5;
                n.r[12] = 0xFFFFFFFF80360000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80245A30u64;
                n.r[5] = n.r[12];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80245A30 => {
                cyc += 6;
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[17] = n.r[2];
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80245A48u64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245a48(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245A48 => {
                cyc += 33;
                n.r[10] = 0xFFFFFFFF802F0000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_add(0x4868)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[25] = ((n.r[16] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[17] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[12] = n.r8(n.r[9] as u32) as u64;
                n.r[11] = n.r8(n.r[25] as u32) as u64;
                n.r[14] = 0xFFFFFFFF80300000u64;
                n.r[13] = ((n.r[12] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[12] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[13] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r16((n.r[24] as u32).wrapping_add(0x10)) as u64;
                n.r[11] = n.r16((n.r[25] as u32).wrapping_add(0xE)) as u64;
                n.r[9] = 0xFFFFFFFF80210000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[15] = ((n.r[8] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[24] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[12] as u32).wrapping_sub(0x38)) as u64;
                n.r[8] = ((n.r[16] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[8] as u32) as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFEu64;
                n.r[25] = n.r[13] & n.r[1];
                n.r[13] = ((n.r[17] as u32).wrapping_add(n.r[10] as u32)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80245AC8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245ac8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245AC8 => {
                cyc += 22;
                n.r[8] = n.r8(n.r[13] as u32) as u64;
                n.r[15] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[15] = ((n.r[15] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[24] = ((n.r[15] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = n.r16((n.r[24] as u32).wrapping_add(0x10)) as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r16((n.r[15] as u32).wrapping_add(0xE)) as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[4] = 0x0u64;
                n.r[10] = ((n.r[12] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32) << 2) as i32 as i64 as u64;
                n.r[8] = ((n.r[13] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.w16((n.r[8] as u32).wrapping_sub(0x38), n.r[25] as u16);
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245B20u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80245B20 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80360000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[17] = n.r[2];
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80245B38u64;
                n.r[5] = n.r[14];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245b38(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245B38 => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4868)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[12] = ((n.r[16] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = ((n.r[17] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[8] as u32) as u64;
                n.r[24] = n.r8(n.r[12] as u32) as u64;
                n.r[13] = 0xFFFFFFFF80300000u64;
                n.r[14] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[13] = ((n.r[13] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[14] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r16((n.r[9] as u32).wrapping_add(0x10)) as u64;
                n.r[24] = n.r16((n.r[12] as u32).wrapping_add(0xE)) as u64;
                n.r[8] = 0xFFFFFFFF80210000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0xFFFFC070)) as i32 as i64 as u64;
                n.r[10] = ((n.r[25] as u32).wrapping_add(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[10] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[9] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[14] = n.r16((n.r[11] as u32).wrapping_sub(0x38)) as u64;
                n.r[25] = ((n.r[16] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[24] = n.r8(n.r[25] as u32) as u64;
                n.r[12] = n.r[14] | 0x800u64;
                n.r[14] = ((n.r[17] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r8(n.r[14] as u32) as u64;
                n.cycles = cyc; n.pc = 0x80245BB8; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245bb8(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245BB8 => {
                cyc += 17;
                n.r[10] = ((n.r[24] as u32) << 3) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[24] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[24] = ((n.r[25] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32).wrapping_sub(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[24] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = n.r16((n.r[9] as u32).wrapping_add(0x10)) as u64;
                n.r[10] = ((n.r[24] as u32).wrapping_add(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[9] = n.r16((n.r[10] as u32).wrapping_add(0xE)) as u64;
                n.r[15] = ((n.r[11] as u32).wrapping_add(n.r[9] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[14] = ((n.r[14] as u32) << 2) as i32 as i64 as u64;
                n.r[25] = ((n.r[14] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245BFCu64;
                n.w16((n.r[25] as u32).wrapping_sub(0x38), n.r[12] as u16);
                n.cycles = cyc; n.pc = 0x8026B8F8; return;
            }
            0x80245BFC => {
                cyc += 5;
                n.r[24] = 0xFFFFFFFF80360000u64;
                n.r[24] = n.r32((n.r[24] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80245C10u64;
                n.r[5] = n.r[24];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80245C10 => {
                cyc += 7;
                n.r[16] = n.r[2];
                n.r[4] = 0xFFFFFFFF802F0000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(n.r[16] as u32)) as i32 as i64 as u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4868)) as u64;
                n.r[13] = n.r[4] | 0x8000u64;
                n.r[31] = 0xFFFFFFFF80245C2Cu64;
                n.r[4] = n.r[13];
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80245C2C => {
                cyc += 5;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80245C40u64;
                n.r[5] = n.r[10];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80245C40 => {
                cyc += 6;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[18] = n.r[2];
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80245C58u64;
                n.r[5] = n.r[11];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245c58(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245C58 => {
                cyc += 6;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[17] = n.r[2];
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80245C70u64;
                n.r[5] = n.r[9];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            0x80245C70 => {
                cyc += 33;
                n.r[15] = 0xFFFFFFFF802F0000u64;
                n.r[15] = ((n.r[15] as u32).wrapping_add(0x4868)) as i32 as i64 as u64;
                n.r[10] = ((n.r[17] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[11] = n.r8(n.r[10] as u32) as u64;
                n.r[14] = ((n.r[16] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[8] = n.r8(n.r[14] as u32) as u64;
                n.r[9] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = 0xFFFFFFFF80300000u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[8] as u32) << 3) as i32 as i64 as u64;
                n.r[25] = ((n.r[25] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[10] = ((n.r[18] as u32).wrapping_add(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[11] = n.r8(n.r[10] as u32) as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r16((n.r[24] as u32).wrapping_add(0x10)) as u64;
                n.r[8] = n.r16((n.r[14] as u32).wrapping_add(0xE)) as u64;
                n.r[9] = ((n.r[11] as u32) << 3) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[9] = ((n.r[9] as u32) << 2) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_add(0xFFFFFFFD)) as i32 as i64 as u64;
                n.r[14] = ((n.r[9] as u32).wrapping_add(n.r[25] as u32)) as i32 as i64 as u64;
                n.w16((n.r[14] as u32).wrapping_add(0x18), n.r[24] as u16);
                n.r[13] = 0xFFFFFFFF80360000u64;
                n.r[13] = n.r32((n.r[13] as u32).wrapping_add(0x4AA8)) as i32 as i64 as u64;
                n.r[4] = 0x0u64;
                n.r[31] = 0xFFFFFFFF80245CF4u64;
                n.r[5] = n.r[13];
                n.cycles = cyc; n.pc = 0x8026F92C; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245cf4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245CF4 => {
                cyc += 26;
                n.r[8] = 0xFFFFFFFF802F0000u64;
                n.r[8] = ((n.r[8] as u32).wrapping_add(0x4868)) as i32 as i64 as u64;
                n.r[16] = n.r[2];
                n.r[12] = ((n.r[16] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[15] = n.r8(n.r[12] as u32) as u64;
                n.r[14] = ((n.r[16] as u32).wrapping_add(n.r[8] as u32)) as i32 as i64 as u64;
                n.r[13] = n.r8(n.r[14] as u32) as u64;
                n.r[10] = ((n.r[15] as u32) << 3) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80300000u64;
                n.r[10] = ((n.r[10] as u32).wrapping_sub(n.r[15] as u32)) as i32 as i64 as u64;
                n.r[10] = ((n.r[10] as u32) << 2) as i32 as i64 as u64;
                n.r[11] = ((n.r[11] as u32).wrapping_add(0xFFFF8BDC)) as i32 as i64 as u64;
                n.r[9] = ((n.r[10] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[25] = n.r32((n.r[9] as u32).wrapping_add(0x8)) as i32 as i64 as u64;
                n.r[12] = ((n.r[13] as u32) << 3) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32).wrapping_sub(n.r[13] as u32)) as i32 as i64 as u64;
                n.r[12] = ((n.r[12] as u32) << 2) as i32 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFF7u64;
                n.r[15] = ((n.r[12] as u32).wrapping_add(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[24] = n.r[25] & n.r[1];
                n.w32((n.r[15] as u32).wrapping_add(0x8), n.r[24] as u32);
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA60)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245D5Cu64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            0x80245D5C => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4A60)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80245D70u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x801EE800; return;
            }
            0x80245D70 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.r[31] = 0xFFFFFFFF80245D84u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5438), n.r[2] as u8);
                n.cycles = cyc; n.pc = 0x801E8C40; return;
            }
            0x80245D84 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80245D90u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x5438)) as u64;
                n.cycles = cyc; n.pc = 0x801EC30C; return;
            }
            0x80245D90 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80245D9Cu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x5438)) as u64;
                n.cycles = cyc; n.pc = 0x801EC288; return;
            }
            0x80245D9C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245DA4u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245da4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245DA4 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245DACu64;
                n.cycles = cyc; n.pc = 0x801EF1E0; return;
            }
            0x80245DAC => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A71), n.r[2] as u8);
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r8((n.r[10] as u32).wrapping_add(0x4A71)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[10] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245DC8;
                }
            }
            0x80245DC8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245DD0u64;
                n.cycles = cyc; n.pc = 0x801F55D8; return;
            }
            0x80245DD0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245DD8;
                }
            }
            0x80245DD8 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245DE0u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80245DE0 => {
                cyc += 6;
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r32((n.r[8] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[9] = 0xFFFFFFFF80360000u64;
                n.r[9] = n.r32((n.r[9] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                let b_taken = n.r[8] != 0u64;
                n.r[1] = 0x4000u64;
                if b_taken {
                    cur_pc = 0x80245E14;
                } else {
                    cur_pc = 0x80245DF8;
                }
            }
            0x80245DF8 => {
                cyc += 2;
                let b_taken = n.r[9] != n.r[1];
                if b_taken {
                    cur_pc = 0x80245E14;
                } else {
                    cur_pc = 0x80245E00;
                }
            }
            0x80245E00 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80220000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFF9F50)) as i32 as i64 as u64;
                n.r[5] = 0u64;
                n.r[31] = 0xFFFFFFFF80245E14u64;
                n.r[6] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4910; return;
            }
            0x80245E14 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245E1Cu64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x802D4A50; return;
            }
            0x80245E1C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245E24u64;
                n.r[4] = 0u64;
                n.cycles = cyc; n.pc = 0x80256A34; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245e24(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245E24 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245E2Cu64;
                n.cycles = cyc; n.pc = 0x802661EC; return;
            }
            0x80245E2C => {
                cyc += 5;
                n.r[25] = 0xFFFFFFFF802F0000u64;
                n.r[25] = n.r32((n.r[25] as u32).wrapping_sub(0x7424)) as i32 as i64 as u64;
                n.r[1] = 0x32u64;
                let b_taken = n.r[25] != n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245E40;
                }
            }
            0x80245E40 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245E48u64;
                n.r[4] = 0x8024u64;
                n.cycles = cyc; n.pc = 0x8026AF6C; return;
            }
            0x80245E48 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245E50;
                }
            }
            0x80245E50 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245E58u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80245E58 => {
                cyc += 6;
                n.r[14] = 0xFFFFFFFF80310000u64;
                n.r[14] = n.r32((n.r[14] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[13] = ((n.r[14] as u32).wrapping_sub(n.r[14] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[13] < 0xFu64 { 1 } else { 0 };
                let b_taken = n.r[1] == 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x54), n.r[14] as u32);
                if b_taken {
                    cur_pc = 0x80245E8C;
                } else {
                    cur_pc = 0x80245E70;
                }
            }
            0x80245E70 => {
                cyc += 7;
                n.r[12] = 0xFFFFFFFF80310000u64;
                n.r[12] = n.r32((n.r[12] as u32).wrapping_add(0x56C4)) as i32 as i64 as u64;
                n.r[11] = n.r32((n.r[29] as u32).wrapping_add(0x54)) as i32 as i64 as u64;
                n.r[24] = ((n.r[12] as u32).wrapping_sub(n.r[11] as u32)) as i32 as i64 as u64;
                n.r[1] = if n.r[24] < 0xFu64 { 1 } else { 0 };
                let b_taken = n.r[1] != 0u64;
                if b_taken {
                    if cyc >= n.next_event { n.cycles = cyc; n.pc = 0x80245E70; return; }
                    cur_pc = 0x80245E70;
                } else {
                    cur_pc = 0x80245E8C;
                }
            }
            0x80245E8C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245E94u64;
                n.cycles = cyc; n.pc = 0x801ED790; return;
            }
            0x80245E94 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245E9Cu64;
                n.r[4] = 0x3u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x80245E9C => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245EA4u64;
                n.cycles = cyc; n.pc = 0x801EF1E0; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245ea4(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245EA4 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A71), n.r[2] as u8);
                n.r[15] = 0xFFFFFFFF80360000u64;
                n.r[15] = n.r8((n.r[15] as u32).wrapping_add(0x4A71)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[15] == n.r[1];
                if b_taken {
                    cur_pc = 0x80245EC8;
                } else {
                    cur_pc = 0x80245EC0;
                }
            }
            0x80245EC0 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245EC8u64;
                n.cycles = cyc; n.pc = 0x801F55D8; return;
            }
            0x80245EC8 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80245ED4u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801E8C40; return;
            }
            0x80245ED4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80245EE0u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x5438)) as u64;
                n.cycles = cyc; n.pc = 0x801EC30C; return;
            }
            0x80245EE0 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246FD4; return;
                } else {
                    cur_pc = 0x80245EE8;
                }
            }
            0x80245EE8 => {
                cyc += 7;
                n.r[10] = 0xFFFFFFFF80360000u64;
                n.r[10] = n.r32((n.r[10] as u32).wrapping_add(0x4A90)) as i32 as i64 as u64;
                n.r[11] = 0xFFFFFFFF80360000u64;
                n.r[11] = n.r32((n.r[11] as u32).wrapping_add(0x4A94)) as i32 as i64 as u64;
                n.w32((n.r[29] as u32).wrapping_add(0x40), n.r[10] as u32);
                let b_taken = n.r[10] != 0u64;
                n.w32((n.r[29] as u32).wrapping_add(0x44), n.r[11] as u32);
                if b_taken {
                    cur_pc = 0x80245F10;
                } else {
                    cur_pc = 0x80245F04;
                }
            }
            0x80245F04 => {
                cyc += 3;
                n.r[1] = 0x40u64;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245F78; return;
                } else {
                    cur_pc = 0x80245F10;
                }
            }
            0x80245F10 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x400u64;
                if b_taken {
                    cur_pc = 0x80245F20;
                } else {
                    cur_pc = 0x80245F18;
                }
            }
            0x80245F18 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245F78; return;
                } else {
                    cur_pc = 0x80245F20;
                }
            }
            0x80245F20 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x20000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245F30; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80245F28; return;
                }
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245f28(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245F28 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80245F78; return;
                } else {
                    cur_pc = 0x80245F30;
                }
            }
            0x80245F30 => {
                cyc += 2;
                let b_taken = n.r[10] != 0u64;
                n.r[1] = 0x40000000u64;
                if b_taken {
                    cur_pc = 0x80245F3C;
                } else {
                    cur_pc = 0x80245F38;
                }
            }
            0x80245F38 => {
                cyc += 2;
                let b_taken = n.r[11] == n.r[1];
                n.r[1] = 0x400u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246010; return;
                } else {
                    cur_pc = 0x80245F40;
                }
            }
            0x80245F3C => {
                cyc += 2;
                n.r[1] = 0x400u64;
                cur_pc = 0x80245F40;
            }
            0x80245F40 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x80245F4C;
                } else {
                    cur_pc = 0x80245F48;
                }
            }
            0x80245F48 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x800000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246030; return;
                } else {
                    cur_pc = 0x80245F50;
                }
            }
            0x80245F4C => {
                cyc += 2;
                n.r[1] = 0x800000u64;
                cur_pc = 0x80245F50;
            }
            0x80245F50 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x80245F5C;
                } else {
                    cur_pc = 0x80245F58;
                }
            }
            0x80245F58 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                n.r[1] = 0x1000000u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246030; return;
                } else {
                    n.cycles = cyc; n.pc = 0x80245F60; return;
                }
            }
            0x80245F5C => {
                cyc += 2;
                n.r[1] = 0x1000000u64;
                n.cycles = cyc; n.pc = 0x80245F60; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245f60(n: &mut N64) {
    let mut cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245F60 => {
                cyc += 2;
                let b_taken = n.r[10] != n.r[1];
                if b_taken {
                    cur_pc = 0x80245F70;
                } else {
                    cur_pc = 0x80245F68;
                }
            }
            0x80245F68 => {
                cyc += 2;
                let b_taken = n.r[11] == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x80246030; return;
                } else {
                    cur_pc = 0x80245F70;
                }
            }
            0x80245F70 => {
                cyc += 2;
                let b_taken = 0u64 == 0u64;
                if b_taken {
                    n.cycles = cyc; n.pc = 0x802460F4; return;
                } else {
                    cur_pc = 0x80245F78;
                }
            }
            0x80245F78 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245F80u64;
                n.cycles = cyc; n.pc = 0x80255DC8; return;
            }
            0x80245F80 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245F88u64;
                n.r[4] = 0x1u64;
                n.cycles = cyc; n.pc = 0x80200714; return;
            }
            0x80245F88 => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245F90u64;
                n.cycles = cyc; n.pc = 0x801EF1E0; return;
            }
            0x80245F90 => {
                cyc += 7;
                n.r[1] = 0xFFFFFFFF80360000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x4A71), n.r[2] as u8);
                n.r[8] = 0xFFFFFFFF80360000u64;
                n.r[8] = n.r8((n.r[8] as u32).wrapping_add(0x4A71)) as i8 as i64 as u64;
                n.r[1] = 0xFFFFFFFFFFFFFFFFu64;
                let b_taken = n.r[8] == n.r[1];
                if b_taken {
                    cur_pc = 0x80245FB4;
                } else {
                    cur_pc = 0x80245FAC;
                }
            }
            0x80245FAC => {
                cyc += 2;
                n.r[31] = 0xFFFFFFFF80245FB4u64;
                n.cycles = cyc; n.pc = 0x801F55D8; return;
            }
            0x80245FB4 => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[31] = 0xFFFFFFFF80245FC0u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x4AE8)) as u64;
                n.cycles = cyc; n.pc = 0x801E8C40; return;
            }
            0x80245FC0 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80370000u64;
                n.r[5] = 0xFFFFFFFF80370000u64;
                n.r[5] = ((n.r[5] as u32).wrapping_add(0xFFFFEA70)) as i32 as i64 as u64;
                n.r[31] = 0xFFFFFFFF80245FD4u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0xFFFFEA90)) as i32 as i64 as u64;
                n.cycles = cyc; n.pc = 0x80285A78; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

pub fn f_80245fd4(n: &mut N64) {
    let cur_pc = n.pc;
    let mut cyc = n.cycles;
    loop {
        match cur_pc {
            0x80245FD4 => {
                cyc += 5;
                n.r[4] = 0xFFFFFFFF80360000u64;
                n.r[4] = ((n.r[4] as u32).wrapping_add(0x4A60)) as i32 as i64 as u64;
                n.r[5] = 0x1u64;
                n.r[31] = 0xFFFFFFFF80245FE8u64;
                n.r[6] = 0u64;
                n.cycles = cyc; n.pc = 0x801EE800; return;
            }
            0x80245FE8 => {
                cyc += 5;
                n.r[1] = 0xFFFFFFFF80310000u64;
                n.w8((n.r[1] as u32).wrapping_add(0x5438), n.r[2] as u8);
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80245FFCu64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x5438)) as u64;
                n.cycles = cyc; n.pc = 0x801EC30C; return;
            }
            0x80245FFC => {
                cyc += 3;
                n.r[4] = 0xFFFFFFFF80310000u64;
                n.r[31] = 0xFFFFFFFF80246008u64;
                n.r[4] = n.r8((n.r[4] as u32).wrapping_add(0x5438)) as u64;
                n.cycles = cyc; n.pc = 0x801EC288; return;
            }
            _ => { n.cycles = cyc; n.pc = cur_pc; n.on_uncompiled(); return; }
        }
    }
}

